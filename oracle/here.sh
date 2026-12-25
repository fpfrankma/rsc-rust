# What differs between Windows (Git Bash) and macOS or Linux, for the scripts here. They source it from the project's folder.
if command -v cygpath > /dev/null; then
    native() { cygpath -m "$1"; }
    SEP=';' EXE=.exe NOWHERE=NUL
else
    native() { printf '%s\n' "$1"; }
    SEP=: EXE= NOWHERE=/dev/null
    # The original reads its files in the encoding of the system, and all comparisons were made with that of Windows.
    export JDK_JAVA_OPTIONS=-Dfile.encoding=Cp1252
fi
PYTHON=$(command -v python3 || command -v python)
# On Windows python3 can be the Store's stand-in, which does nothing.
[ "$EXE" ] && PYTHON=python
# The original's libraries, as a class path.
libraries() { for jar in "$(native "$PWD")"/cache/openrsc/lib/*.jar; do printf "%s$SEP" "$jar"; done; }
# macOS has no timeout.
command -v timeout > /dev/null || timeout() { perl -e 'alarm shift; exec @ARGV or die' "$@"; }
export SEP EXE NOWHERE PYTHON
export -f native libraries
[ "$(type -t timeout)" = function ] && export -f timeout
true
