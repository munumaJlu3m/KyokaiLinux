if [ -z "${DISPLAY:-}" ] && [ "$(tty)" = "/dev/tty1" ] && [ -x /usr/local/bin/kyokai-installer ] && [ ! -f /run/kyokai-installer-ran ]; then
    touch /run/kyokai-installer-ran
    /usr/local/bin/kyokai-installer || true
    echo ""
    echo "Exited KyokaiLinux installer. Run 'kyokai-installer' to start again or 'reboot'."
fi
