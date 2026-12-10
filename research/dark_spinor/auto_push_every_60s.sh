#!/bin/bash
# Compatibility launcher. The main publisher owns the 60-second loop.
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
exec "$PROJECT_ROOT/push_to_main.sh" "$@"
