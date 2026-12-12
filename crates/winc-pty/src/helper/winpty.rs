//! Windows 10 1809 以前没有 ConPTY。按 winpty 0.4.3 的 C ABI 启动隐藏控制台，
//! 输入输出仍交给与 ConPTY 相同的读写线程。不从 PATH 或工作目录搜索 DLL。

use std::ffi::{c_int, c_void};
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::{null, null_mut};

use libloading::os::windows::Library;
use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING};
use windows_sys::Win32::System::JobObjects::AssignProcessToJobObject;
use windows_sys::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

use super::{
    Command, Console, Size, Started, command_line, coord, environment_block, new_job, wide,
};

// winpty.h 的不透明对象。调用约定是 C（不是 32 位 Windows 的 stdcall）。
type Ptr = *mut c_void;
type ErrorOut = *mut Ptr;
type Wstr = *const u16;
type Free = unsafe extern "C" fn(Ptr);

struct Api {
    config: unsafe extern "C" fn(u64, ErrorOut) -> Ptr,
    initial_size: unsafe extern "C" fn(Ptr, c_int, c_int),
    config_free: Free,
    open: unsafe extern "C" fn(Ptr, ErrorOut) -> Ptr,
    free: Free,
    agent: unsafe extern "C" fn(Ptr) -> HANDLE,
    conin: unsafe extern "C" fn(Ptr) -> Wstr,
    conout: unsafe extern "C" fn(Ptr) -> Wstr,
    spawn_config: unsafe extern "C" fn(u64, Wstr, Wstr, Wstr, Wstr, ErrorOut) -> Ptr,
    spawn_config_free: Free,
    spawn: unsafe extern "C" fn(Ptr, Ptr, *mut HANDLE, *mut HANDLE, *mut u32, ErrorOut) -> c_int,
    resize: unsafe extern "C" fn(Ptr, c_int, c_int, ErrorOut) -> c_int,
    error_msg: unsafe extern "C" fn(Ptr) -> Wstr,
    error_free: Free,
    // 全部函数指针由此库导出，所有对象释放后才能卸载。
    _library: Library,
}

impl Api {
    fn load() -> io::Result<Self> {
        let dll = std::env::current_exe()?.with_file_name("winpty.dll");
        // SAFETY: 只加载随 helper 安装的、固定 ABI 的库，依赖也只从安装目录和系统目录加载。
        let lib = unsafe {
            Library::load_with_flags(
                &dll,
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        }
        .map_err(|e| io::Error::other(format!("winpty: {}: {e}", dll.display())))?;
        macro_rules! symbol {
            ($name:literal) => {{
                // SAFETY: 类型取自 winpty.h；_library 在函数指针使用期间一直有效。
                unsafe { *lib.get(concat!("winpty_", $name, "\0").as_bytes()).map_err(io::Error::other)? }
            }};
        }
        Ok(Self {
            config: symbol!("config_new"),
            initial_size: symbol!("config_set_initial_size"),
            config_free: symbol!("config_free"),
            open: symbol!("open"),
            free: symbol!("free"),
            agent: symbol!("agent_process"),
            conin: symbol!("conin_name"),
            conout: symbol!("conout_name"),
            spawn_config: symbol!("spawn_config_new"),
            spawn_config_free: symbol!("spawn_config_free"),
            spawn: symbol!("spawn"),
            resize: symbol!("set_size"),
            error_msg: symbol!("error_msg"),
            error_free: symbol!("error_free"),
            _library: lib,
        })
    }

    fn error(&self, operation: &str, err: Ptr) -> io::Error {
        if err.is_null() {
            return io::Error::other(format!("winpty: {operation} failed"));
        }
        // SAFETY: 失败调用把 err 的所有权交给本函数，消息以 NUL 结尾，在释放前复制。
        let message = unsafe {
            let msg = (self.error_msg)(err);
            let mut len = 0;
            while !msg.add(len).read().eq(&0) {
                len += 1;
            }
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(msg, len));
            (self.error_free)(err);
            text
        };
        io::Error::other(format!("winpty: {operation}: {message}"))
    }
}

pub(super) struct Session {
    api: Api,
    handle: Ptr,
}

impl Session {
    pub(super) fn resize(&self, size: Size) {
        let size = coord(size);
        // SAFETY: session 活着且调用方持有 console 锁，不会同时 free。
        unsafe {
            (self.api.resize)(
                self.handle,
                i32::from(size.X.max(1)),
                i32::from(size.Y.max(1)),
                null_mut(),
            )
        };
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: 独占 open 返回的非空对象，只释放一次，控制管道随之断开。
        unsafe { (self.api.free)(self.handle) };
    }
}

fn pipe(name: Wstr, access: u32) -> io::Result<std::fs::File> {
    // SAFETY: name 是仍存活的 winpty 对象给出的管道名。仅连接已存在的管道，不继承句柄。
    let handle = unsafe { CreateFileW(name, access, 0, null(), OPEN_EXISTING, 0, null_mut()) };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: CreateFileW 成功后句柄归此 File 所有。
    Ok(unsafe { std::fs::File::from_raw_handle(handle) })
}

pub(super) fn start(command: &Command<'_>) -> io::Result<Started> {
    let api = Api::load()?;
    let mut err = null_mut();
    let size = coord(command.size);
    // SAFETY: 所有出参可写；config 只用于设置尺寸和 open，之后立即释放。
    let handle = unsafe {
        let config = (api.config)(0, &mut err);
        if config.is_null() {
            return Err(api.error("config", err));
        }
        (api.initial_size)(config, i32::from(size.X.max(1)), i32::from(size.Y.max(1)));
        let handle = (api.open)(config, &mut err);
        (api.config_free)(config);
        handle
    };
    if handle.is_null() {
        return Err(api.error("open winpty-agent.exe", err));
    }
    let session = Box::new(Session { api, handle });
    let api = &session.api;
    let job = new_job()?;
    // SAFETY: 先把 agent 放进作业，再让它启动 shell；子进程从出生就继承作业。agent 句柄是借用的。
    if unsafe { AssignProcessToJobObject(job.as_raw_handle(), (api.agent)(handle)) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: 数据管道名由 session 持有，连接时 session 仍在。
    let (input, output) = unsafe {
        (
            pipe((api.conin)(handle), GENERIC_WRITE)?,
            pipe((api.conout)(handle), GENERIC_READ)?,
        )
    };
    let line = command_line(command);
    let cwd = wide(&String::from_utf8_lossy(command.cwd));
    let env = environment_block(command.env);
    let mut process = null_mut();
    const AUTO_SHUTDOWN: u64 = 1;
    // SAFETY: line/cwd 以 NUL 结尾，env 以两个 NUL 结尾；配置复制字符串。spawn 成功时
    // 将子进程句柄交给调用方；不请求主线程句柄。最后一次控制台采样和 EOF 由 agent 负责。
    unsafe {
        let cfg = (api.spawn_config)(
            AUTO_SHUTDOWN,
            null(),
            line.as_ptr(),
            cwd.as_ptr(),
            env.as_ptr(),
            &mut err,
        );
        if cfg.is_null() {
            return Err(api.error("spawn config", err));
        }
        let ok = (api.spawn)(handle, cfg, &mut process, null_mut(), null_mut(), &mut err);
        (api.spawn_config_free)(cfg);
        if ok == 0 {
            return Err(api.error("spawn", err));
        }
    }
    // SAFETY: winpty_spawn 成功，进程句柄未转交给其他所有者。
    let process = unsafe { OwnedHandle::from_raw_handle(process) };
    Ok(Started {
        console: Console::Legacy(session),
        input,
        output,
        process,
        job,
    })
}
