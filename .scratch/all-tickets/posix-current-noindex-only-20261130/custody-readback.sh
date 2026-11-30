#!/bin/sh
set -eux

# A later read-only custody probe; it does not replay the product tests.
ssh -G lllm | grep -E '^(hostname|user|hostkeyalias|stricthostkeychecking) '
ssh -o BatchMode=yes -o StrictHostKeyChecking=yes -o ConnectTimeout=10 -v lllm '
  set -eux
  hostname
  whoami
  cd /home/Daniel/projects/rhai-dev-infra/verification-20261130-noindex-only-current-linux-lllm
  pwd -P
  sha256sum -c SHA256SUMS
  test ! -e /home/Daniel/.local/share/agent-builds/rhai/noindex-only-current-rhHHPL
  printf "linux_owned_session_absent=/home/Daniel/.local/share/agent-builds/rhai/noindex-only-current-rhHHPL\n"
'
test ! -e /Users/hoppworks/.local/share/agent-builds/rhai/noindex-only-current-Vn46Rh
printf 'darwin_owned_session_absent=/Users/hoppworks/.local/share/agent-builds/rhai/noindex-only-current-Vn46Rh\n'
