#!/bin/bash
set -euo pipefail

export PGDATA="$(pwd)/postgres"
export PGHOST="$PGDATA"

# Reset ANSI formatting on exit (normal white text with blinking cursor)
trap 'printf "\033[?25h\033[0m"' EXIT

# Credit: Per-Project Postgres
init() {
    if [[ ! -d "$PGDATA" ]]; then
        # If the data directory doesn't exist, create an empty one, and...
        initdb -D "$PGDATA"
        # ...configure it to listen only on the Unix socket, and...
        cat >> "$PGDATA/postgresql.conf" <<-EOF
            listen_addresses = ''
            unix_socket_directories = '$PGHOST'
EOF
        # ...create a database using the name Postgres defaults to.
        echo "CREATE DATABASE $USER;" | postgres --single -E postgres
    else
        echo "Database already exists in $PGDATA"
    fi
}

# Maybe cases where it's easier to delete and reinitialize db?
delete() {
    if [[ -d "$PGDATA" ]]; then
        echo "DELETE DATABASE $PGDATA;"
        for i in {5..0}; do
            # Hint rewrites same line in muted font with no cursor
            printf '\r\033[?25l\033[2m (Ctrl+C in %d to abort)' "$i"
            sleep 1
        done
        rm -rf "$PGDATA"
        # Remove hint, restore regular style and cursor
        printf '\r\033[2K\033[?25h\033[0m\nDatabase deleted\n'
    else
        echo "No database found at $PGDATA"
    fi
}

# Credit: bash script from Mastodon thread of 11/27
start() {
    pg_ctl -D "$PGDATA" -l "$PGDATA/server.log" start
}

connect() {
    psql "$USER"
}

status() {
    pg_ctl -D "$PGDATA" status
}

stop() {
    pg_ctl -D "$PGDATA" stop
}

case "$1" in
    init)
        init
        ;;
    start)
        start
        ;;
    stop)
        stop
        ;;
    status)
        status
        ;;
    connect)
        connect
        ;;
    delete)
        delete
        ;;
    *)
        echo "Usage: ./devdb.sh {init|start|stop|status|connect|delete}"
        exit 1
        ;;
esac