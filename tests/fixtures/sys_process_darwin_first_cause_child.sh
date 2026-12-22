# Invoked by the macOS first-cause regression through /bin/sh.
set -f
pid=$$
pgid=$(/bin/ps -o pgid= -p "$pid" | /usr/bin/tr -d '[:space:]')
case "$pgid" in
    ''|*[!0-9]*) printf 'invalid process group\n' >&2; exit 2 ;;
esac

tmp="$RHAI_FIRST_ID.tmp"
printf 'child-pid=%s child-pgid=%s\n' "$pid" "$pgid" > "$tmp"
/bin/mv "$tmp" "$RHAI_FIRST_ID"
count=0
while [ "$count" -lt 513 ]; do
    printf '\377'
    count=$((count + 1))
done
tmp="$RHAI_FIRST_OUT_ACK.tmp"
printf 'child-stdout-write-acknowledged\n' > "$tmp"
/bin/mv "$tmp" "$RHAI_FIRST_OUT_ACK"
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
/bin/mv "$tmp" "$RHAI_FIRST_ERR_ACK"
count=0
while [ ! -e "$RHAI_FIRST_IDENTITY_ACK" ] && [ "$count" -lt 15000 ]; do
    /bin/sleep 0.002
    count=$((count + 1))
done
