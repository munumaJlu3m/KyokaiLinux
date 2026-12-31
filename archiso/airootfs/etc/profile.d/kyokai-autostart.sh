if [ -z "${DISPLAY:-}" ] && [ "$(tty)" = "/dev/tty1" ] && [ -x /usr/local/bin/kyokai-installer ]; then
    exec /usr/local/bin/kyokai-installer
fi
