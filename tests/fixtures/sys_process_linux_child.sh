# Invoked by Rust process regressions through /bin/sh -c. Linux /proc is part
# of these tests' independent process identity readback.
set -f
pid=$$
IFS= read -r proc_stat < "/proc/$pid/stat" || :
proc_fields=${proc_stat##*) }
set -- $proc_fields
pgid=$3
shift 19
start=$1

case "$RHAI_TEST_CHILD_MODE" in
overlap)
    printf xy
    tmp="$RHAI_TEST_OVERLAP_READY.tmp"
    printf 'child-pid=%s child-pgid=%s child-start=%s ready=1\n' "$pid" "$pgid" "$start" > "$tmp"
    mv "$tmp" "$RHAI_TEST_OVERLAP_READY"
    exec /bin/sleep 30
    ;;
first-cause)
    tmp="$RHAI_FIRST_ID.tmp"
    printf 'child-pid=%s child-pgid=%s child-start=%s\n' "$pid" "$pgid" "$start" > "$tmp"
    mv "$tmp" "$RHAI_FIRST_ID"
    count=0
    while [ "$count" -lt 513 ]; do
        printf '\377'
        count=$((count + 1))
    done
    tmp="$RHAI_FIRST_OUT_ACK.tmp"
    printf 'child-stdout-write-acknowledged\n' > "$tmp"
    mv "$tmp" "$RHAI_FIRST_OUT_ACK"
    count=0
    while [ ! -e "$RHAI_FIRST_GATE" ] && [ "$count" -lt 5000 ]; do
        /bin/sleep 0.002
        count=$((count + 1))
    done
    count=0
    while [ "$count" -lt 513 ]; do
        printf '\376' >&2
        count=$((count + 1))
    done
    tmp="$RHAI_FIRST_ERR_ACK.tmp"
    printf 'child-stderr-write-acknowledged\n' > "$tmp"
    mv "$tmp" "$RHAI_FIRST_ERR_ACK"
    count=0
    while [ ! -e "$RHAI_FIRST_IDENTITY_ACK" ] && [ "$count" -lt 15000 ]; do
        /bin/sleep 0.002
        count=$((count + 1))
    done
    ;;
*)
    printf 'unknown process fixture mode\n' >&2
    exit 2
    ;;
esac
