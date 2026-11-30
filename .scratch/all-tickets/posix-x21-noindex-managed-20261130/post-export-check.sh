#!/bin/sh
set -eux

darwin=/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-noindex-managed-zero-cap-darwin
linux_mirror=/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-noindex-managed-zero-cap-workhorse

cd "$darwin"
sha256sum -c SHA256SUMS
darwin_session=$(cat session-dir.txt)
test ! -e "$darwin_session"
printf 'darwin_owned_session_absent=%s\n' "$darwin_session"

cd "$linux_mirror"
sha256sum -c SHA256SUMS

ssh -G workhorse | grep -E '^(hostname|user|hostkeyalias|stricthostkeychecking) '
ssh -o BatchMode=yes -o StrictHostKeyChecking=yes -o ConnectTimeout=10 -v workhorse '
  set -eux
  hostname
  whoami
  cd /root/projects/rhai-dev-infra/verification-20261130-noindex-managed-zero-cap-workhorse
  pwd -P
  sha256sum -c SHA256SUMS
  linux_session=$(cat session-dir.txt)
  test ! -e "$linux_session"
  printf "linux_owned_session_absent=%s\n" "$linux_session"
'
