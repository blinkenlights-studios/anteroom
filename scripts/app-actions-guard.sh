#!/bin/sh
# Only the core constructs these argument lists. No files, project selection or agent steering.
set -eu
axi=/Applications/Infinitary.app/Contents/Resources/axi-bin/infinitary-axi
value() {
    case "$1" in ''|-*) exit 1 ;; esac
}
check() {
    case "${1-}" in
      say)
        value "$2"
        shift 2
        if [ "${1-}" = --card ]; then value "$2"; shift 2; fi
        if [ "${1-}" = --task ]; then value "$2"; shift 2; fi
        if [ "${1-}" = --wait ]; then shift; fi
        [ "$#" = 1 ] && [ "$1" = --json ] || exit 1 ;;
      card)
        value "$3"
        value "$4"
        case "$2" in
          reply) [ "$#" = 5 ] && [ "$5" = --json ] || exit 1 ;;
          act)
            [ "$5" = --version ] || exit 1
            value "$6"
            shift 6
            while [ "$#" -gt 0 ]; do
                [ "$1" = --answer ] || exit 1
                case "$2" in -*|=*) exit 1 ;; ?*=*) ;; *) exit 1 ;; esac
                shift 2
            done ;;
          *) exit 1 ;;
        esac ;;
      *) exit 1 ;;
    esac
}
check "$@"
exec "$axi" "$@"
