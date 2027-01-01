#!/bin/sh
# Check all the Rust examples. Add --rattle to build the Rattle packages too.
exec python3 "$(dirname "$0")/tools/check_all.py" "$@"
