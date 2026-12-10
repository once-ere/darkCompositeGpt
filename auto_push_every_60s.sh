#!/bin/bash
# Start the recurring research-branch publisher from the project root.
exec "$(cd "$(dirname "$0")" && pwd)/research/dark_spinor/auto_push_every_60s.sh" "$@"
