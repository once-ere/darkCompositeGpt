#!/bin/bash
# Compatibility launcher for the explicit-file publisher.
exec "$(cd "$(dirname "$0")" && pwd)/push_to_main.sh" "$@"
