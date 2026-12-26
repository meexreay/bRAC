include firejail.local
include globals.local
include disable-common.inc
include disable-devel.inc
include disable-interpreters.inc
include disable-programs.inc
include disable-shell.inc
include disable-write-mnt.inc
include disable-xdg.inc
include landlock-common.inc
apparmor
caps.drop all
ipc-namespace
machine-id
netfilter
nodvd
nogroups
noinput
nonewprivs
nosound
notv
nou2f
novideo
protocol unix,inet,inet6
seccomp
disable-mnt
private-cache
private-dev
private-etc alternatives,fonts,machine-id
private-opt none
private-tmp
dbus-user none
dbus-system none
deterministic-shutdown
memory-deny-write-execute
restrict-namespaces
