#!/usr/bin/env bash
set -Eeuo pipefail

if [[ "$EUID" -ne 0 ]]; then
  echo "Run this command as root, for example: sudo cyrus-user-setup" >&2
  exit 1
fi

if ! getent passwd cyrus >/dev/null; then
  echo "The cyrus account is missing; check /etc/sysusers.d/cyrus.conf." >&2
  exit 1
fi

echo "Set a strong password for the Cyrus OS desktop account."
passwd cyrus

status="$(passwd -S cyrus | awk '{print $2}')"
if [[ "$status" != "P" && "$status" != "PS" ]]; then
  echo "The account password was not activated (status: $status)." >&2
  exit 1
fi

usermod --append --groups wheel cyrus
install -d -m 0700 -o root -g root /var/lib/cyrus
install -m 0600 -o root -g root /dev/null /var/lib/cyrus/user-ready
echo "The cyrus account is ready. Sign in through Noctalia Greeter."
