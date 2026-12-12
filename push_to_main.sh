#!/bin/bash
# Publish explicit files to main. Without --once repeat every 60 seconds.
set -euo pipefail

usage() {
    cat >&2 <<'HELP'
Usage:
  ./push_to_main.sh --once -- path/to/file [path/to/file ...]
  ./push_to_main.sh -- path/to/file [path/to/file ...]
Use repository-relative file paths. The second command repeats every 60 seconds.
HELP
}
mode=loop
if [ "$#" -gt 0 ] && [ "$1" = --once ]; then
    mode=once
    shift
fi
if [ "$#" -lt 2 ] || [ "$1" != -- ]; then
    usage
    exit 2
fi
shift

project="$(cd "$(dirname "$0")" && pwd -P)"
remote=https://github.com/once-ere/darkCompositeGpt.git
script="$project/push_to_main.sh"

# Reject directories, generated output, and paths through symlinks.
for path in "$@"; do
    case "/$path/" in
        //*) printf 'Use a repository-relative path: %s\n' "$path" >&2; exit 2 ;;
        */../*|*/./*|*//*|*/.git/*|*/target/*|*/__pycache__/*|*/_markdown_*/*)
            printf 'Unsupported publish path: %s\n' "$path" >&2; exit 2 ;;
    esac
    case "$path" in
        *.aux|*.log|*.out|*.toc|*.fls|*.fdb_latexmk|*.synctex*|*.luabridge.lua|*.markdown.in|*/.DS_Store|.DS_Store)
            printf 'Build output stays local: %s\n' "$path" >&2; exit 2 ;;
    esac
    if [ ! -f "$project/$path" ] || [ -L "$project/$path" ]; then
        printf 'Select an existing regular file: %s\n' "$path" >&2
        exit 2
    fi
    if [ "$(cd "$(dirname "$project/$path")" && pwd -P)" != "$(dirname "$project/$path")" ]; then
        printf 'Path traverses a symbolic link: %s\n' "$path" >&2
        exit 2
    fi
done

if [ "$mode" = loop ]; then
    printf '%s\n' 'Publishing the selected files every 60 seconds. Press Ctrl-C to stop.'
    while true; do
        started=$SECONDS
        if ! /bin/bash "$script" --once -- "$@"; then
            printf '%s\n' 'Publish failed. The loop will retry.' >&2
        fi
        delay=$((60 - (SECONDS - started)))
        if [ "$delay" -gt 0 ]; then
            sleep "$delay"
        fi
    done
fi

# Copy only the selected files to a fresh checkout of remote main.
temp="$(mktemp -d /tmp/dark-composite-publish.XXXXXX)"
trap 'rm -rf "$temp"' EXIT
checkout="$temp/main"
git clone --quiet --depth 1 --branch main --single-branch "$remote" "$checkout"
git -C "$checkout" config user.name "$(git -C "$project" config --get user.name)"
git -C "$checkout" config user.email "$(git -C "$project" config --get user.email)"

for path in "$@"; do
    if ! git -C "$checkout" --literal-pathspecs ls-files --error-unmatch -- "$path" >/dev/null 2>&1; then
        # New notes live under a named topic. Refuse to restore a flat archive
        # file simply because a previously running publisher still sees it.
        case "$path" in
            research/dark_spinor/notes/*/*|research/dark_spinor/SL2/notes/*/*|manuscript/*|research/dark_spinor/code/*|research/dark_spinor/SL2/code/*) ;;
            *)
                printf 'New file belongs in a named notes package, manuscript, or code directory: %s\n' "$path" >&2
                exit 2 ;;
        esac
    fi
    mkdir -p "$checkout/$(dirname "$path")"
    cp -p "$project/$path" "$checkout/$path"
done
git -C "$checkout" --literal-pathspecs add -- "$@"
if git -C "$checkout" diff --cached --quiet; then
    printf '%s\n' 'The selected files already match main.'
    exit 0
fi

# GitHub renders no more than 1,000 direct entries in a directory.
git -C "$checkout" --literal-pathspecs ls-files -z | python3 -c '
from collections import defaultdict
from pathlib import PurePosixPath
import os, sys
children = defaultdict(set)
for entry in sys.stdin.buffer.read().split(b"\0"):
    if entry:
        parts = PurePosixPath(os.fsdecode(entry)).parts
        for i, part in enumerate(parts):
            children[parts[:i]].add(part)
crowded = [("/".join(d) or ".", len(kids)) for d, kids in children.items() if len(kids) > 1000]
for name, count in crowded:
    print(f"{name}: {count} entries exceed the GitHub directory listing limit.", file=sys.stderr)
sys.exit(bool(crowded))
'
git -C "$checkout" diff --cached --check
git -C "$checkout" commit -m 'Publish selected research files'
# A non-fast-forward fails safely. The next cycle starts from the new main.
git -C "$checkout" push origin HEAD:refs/heads/main
git -C "$checkout" log -1 --format='Published main %H'
