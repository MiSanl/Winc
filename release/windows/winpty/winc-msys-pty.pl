# Git for Windows Perl, not native Windows Perl. stdin carries framed winpty
# input/resize messages; stdout carries only the MSYS PTY's original VT bytes.
use strict;
use warnings;
use POSIX ();
use Fcntl qw(O_RDWR O_NOCTTY);
use Errno qw(EINTR EIO);

binmode STDIN;
binmode STDOUT;
binmode STDERR;
sub exact {
    my ($length) = @_;
    my $data = '';
    while (length($data) < $length) {
        my $n = sysread(STDIN, $data, $length - length($data), length($data));
        next if !defined($n) && $! == EINTR;
        die qq(winpty: incomplete control frame\n) unless $n;
    }
    return $data;
}
sub send_all {
    my ($out, $data) = @_;
    my $off = 0;
    while ($off < length($data)) {
        my $n = syswrite($out, $data, length($data) - $off, $off);
        next if !defined($n) && $! == EINTR;
        die qq(winpty: write: $!\n) unless $n;
        $off += $n;
    }
}
my ($cols, $rows, $len) = unpack('V3', exact(12));
die qq(winpty: invalid argument block\n) if !$len || $len > 131072;
my @args = split /\0/, exact($len), -1;
die qq(winpty: unterminated argument block\n) unless pop(@args) eq '';
# The agent sends argv before any user input, with NUL separators. Permit
# multiline remote commands but no embedded NULs; always use list-form exec.
@args = map { /\A([^\0]*)\z/ or die qq(winpty: invalid argument\n); $1 } @args;
die qq(winpty: expected interactive SSH\n) unless @args && $args[0] eq '-t';
sysopen(my $master, '/dev/ptmx', O_RDWR | O_NOCTTY) or die qq(winpty: ptmx: $!\n);
binmode $master;
# st_dev identifies the open master. MSYS 3.6 reports /dev/ptmx (5:2)
# in st_rdev for every master, unlike 3.3 which used the PTY number.
my $device = (stat $master)[0];
die qq(winpty: invalid MSYS PTY\n) unless defined $device && ($device >> 16) == 128;
my $slave = '/dev/pty' . ($device & 65535);
sub resize {
    my ($w, $h) = @_;
    my $size = pack('v4', $h, $w, 0, 0);
    ioctl($master, 0x5402, $size) or die qq(winpty: TIOCSWINSZ: $!\n);
}
resize($cols, $rows);
pipe(my $ready, my $signal) or die qq(winpty: pipe: $!\n);
my $pid = fork();
die qq(winpty: fork: $!\n) unless defined $pid;
if (!$pid) {
    close $ready;
    POSIX::setsid() >= 0 or die qq(winpty: setsid: $!\n);
    sysopen(my $tty, $slave, O_RDWR) or die qq(winpty: slave: $!\n);
    close $master;
    for (0..2) { POSIX::dup2(fileno($tty), $_) == $_ or die qq(winpty: dup2: $!\n); }
    close $tty;
    send_all($signal, '1');
    close $signal;
    # Taint mode keeps Perl startup independent of PERL5OPT/PERL5LIB.
    # Use the fixed Git executable; never evaluate the arguments as shell text.
    $ENV{PATH} = '/usr/bin:/mingw64/bin:/bin';
    delete @ENV{qw(IFS CDPATH ENV BASH_ENV)};
    exec {'/usr/bin/ssh.exe'} 'ssh', @args or die qq(winpty: ssh: $!\n);
}
close $signal;
sysread($ready, my $ack, 1) or die qq(winpty: PTY child failed\n);
close $ready;
my $readers = '';
vec($readers, fileno(STDIN), 1) = 1;
vec($readers, fileno($master), 1) = 1;
while (1) {
    my $readable = $readers;
    my $count = select($readable, undef, undef, undef);
    next if $count < 0 && $! == EINTR;
    die qq(winpty: select: $!\n) if $count < 0;
    if (vec($readable, fileno($master), 1)) {
        my $n = sysread($master, my $data, 32768);
        next if !defined($n) && $! == EINTR;
        last if !defined($n) && $! == EIO;
        die qq(winpty: PTY read: $!\n) unless defined $n;
        last unless $n;
        send_all(\*STDOUT, $data);
    }
    if (vec($readable, fileno(STDIN), 1)) {
        my $size = unpack('V', exact(4));
        if ($size) {
            die qq(winpty: invalid input length\n) if $size > 1048576;
            send_all($master, exact($size));
        } else {
            resize(unpack('V2', exact(8)));
        }
    }
}
close $master;
waitpid($pid, 0);
exit(($? & 127) ? 128 + ($? & 127) : $? >> 8);
