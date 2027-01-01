fastfetch() {
    for _kyokai_arg in "$@"; do
        case "$_kyokai_arg" in
            -c|--config|--logo|-l|--help|-h|--version|-v|--list-*)
                command fastfetch "$@"
                return
                ;;
        esac
    done
    if [ -x /usr/local/bin/kyokai-fastfetch ]; then
        /usr/local/bin/kyokai-fastfetch "$@"
    else
        command fastfetch "$@"
    fi
}
