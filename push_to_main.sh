#!/bin/bash
# Publish this project's dark-spinor work to once-ere/darkCompositeGpt main.
# By default, publish immediately and repeat every 60 seconds; stop with Ctrl-C.
# Run once only with: ./push_to_main.sh --once
set -euo pipefail

# Resolve this before entering the loop. Using "$0" later can fail when the
# script was started as `bash push_to_main.sh`, because $0 has no directory
# component and the current directory is not normally searched through PATH.
SCRIPT_PATH="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/$(basename "${BASH_SOURCE[0]}")"

case "${1:-}" in
  "")
    printf '%s\n' "Starting recurring main-branch publishing now."
    while true; do
      cycle_started=$SECONDS
      if ! /bin/bash "$SCRIPT_PATH" --once; then
        printf '%s\n' "Publish failed. The loop will retry."
      fi
      remaining=$((60 - (SECONDS - cycle_started)))
      if [ "$remaining" -gt 0 ]; then
        printf 'Next publish in %s seconds. Press Ctrl-C to stop.\n' "$remaining"
        sleep "$remaining"
      fi
    done
    ;;
  --once)
    shift
    if [ "$#" -ne 0 ]; then
      printf '%s\n' "Usage: ./push_to_main.sh [--once]" >&2
      exit 2
    fi
    ;;
  *)
    printf '%s\n' "Usage: ./push_to_main.sh [--once]" >&2
    exit 2
    ;;
esac

PROJECT_ROOT="$(dirname "$SCRIPT_PATH")"
REMOTE_URL="https://github.com/once-ere/darkCompositeGpt.git"
TEMP_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/darkCompositeGpt-main.XXXXXX")"
CHECKOUT="$TEMP_ROOT/checkout"

cleanup() { rm -rf "$TEMP_ROOT"; }
trap cleanup EXIT

if ! command -v git >/dev/null 2>&1; then
  printf '%s\n' "Git is required. Install Git, then run this script again." >&2
  exit 1
fi
if ! git -C "$PROJECT_ROOT" rev-parse --show-toplevel >/dev/null 2>&1; then
  printf '%s\n' "Cannot find the local Git repository at: $PROJECT_ROOT" >&2
  exit 1
fi
GIT_NAME="$(git -C "$PROJECT_ROOT" config --get user.name || true)"
GIT_EMAIL="$(git -C "$PROJECT_ROOT" config --get user.email || true)"
if [ -z "$GIT_NAME" ] || [ -z "$GIT_EMAIL" ]; then
  printf '%s\n' "Set Git user.name and user.email in this repository before publishing." >&2
  exit 1
fi

printf '%s\n' "Getting the latest destination main branch..."
git clone --quiet --branch main --single-branch "$REMOTE_URL" "$CHECKOUT"
git -C "$CHECKOUT" config user.name "$GIT_NAME"
git -C "$CHECKOUT" config user.email "$GIT_EMAIL"

# The same cache rules cover the source and destination. Match the generated
# LaTeX Markdown directories and bridge files as well as ordinary build output.
generated_dirs=( -name target -o -name '_markdown_*' -o -name __pycache__ )
generated_files=( -name '*.aux' -o -name '*.out' -o -name '*.fls' -o -name '*.fdb_latexmk'
  -o -name '*.log' -o -name '*.luabridge.lua' -o -name '*.markdown.in' -o -name '.DS_Store' )
package_path=research/dark_spinor
if [ -d "$CHECKOUT/$package_path" ]; then
  find "$CHECKOUT/$package_path" \( -type d \( "${generated_dirs[@]}" \) -o -type f \( "${generated_files[@]}" \) \) \
    -prune -exec rm -rf {} +
fi

# Copy only the dark-spinor research package. Ignore OS metadata and the
# unrelated project-wide ignore-file copy at the package root. Keep the Cargo
# package's own .gitignore so future builds stay out of version control.
# Save the file list before copying so that a find error can fail the cycle.
find "$PROJECT_ROOT/$package_path" \
  \( -type d \( -name .git -o "${generated_dirs[@]}" \) -o -type f \( "${generated_files[@]}" \) \) \
  -prune -o -type f -print0 > "$TEMP_ROOT/files"
while IFS= read -r -d '' file; do
  if [ "$file" = "$PROJECT_ROOT/$package_path/.gitignore" ]; then
    continue
  fi
  relative="${file#"$PROJECT_ROOT"/}"
  mkdir -p "$CHECKOUT/$(dirname "$relative")"
  cp -p "$file" "$CHECKOUT/$relative"
done < "$TEMP_ROOT/files"

for file in "NEW HARD RULES.md" "NEW HARD RULES.tex" "NEW HARD RULES.pdf" auto_push_every_60s.sh push_to_main.sh; do
  if [ -f "$PROJECT_ROOT/$file" ]; then
    cp -p "$PROJECT_ROOT/$file" "$CHECKOUT/$file"
  fi
done

git -C "$CHECKOUT" add -A -- research/dark_spinor "NEW HARD RULES.md" "NEW HARD RULES.tex" "NEW HARD RULES.pdf" auto_push_every_60s.sh push_to_main.sh
if git -C "$CHECKOUT" diff --cached --quiet; then
  printf '%s\n' "The project files already match main; there is nothing new to push."
  exit 0
fi

git -C "$CHECKOUT" commit -m "Publish dark-spinor research package"
for attempt in 1 2 3; do
  if git -C "$CHECKOUT" push origin HEAD:refs/heads/main; then
    commit="$(git -C "$CHECKOUT" rev-parse --short HEAD)"
    printf '\nPublished commit %s to main.\n' "$commit"
    printf '%s\n' "https://github.com/once-ere/darkCompositeGpt/tree/main"
    exit 0
  fi
  if [ "$attempt" -lt 3 ]; then
    printf '%s\n' "main changed during the push; syncing the latest main and retrying..."
    git -C "$CHECKOUT" fetch origin main
    if ! git -C "$CHECKOUT" rebase origin/main; then
      git -C "$CHECKOUT" rebase --abort || true
      printf '%s\n' "A main-branch conflict needs review. No force-push was attempted." >&2
      exit 1
    fi
  fi
done
printf '%s\n' "Could not push after three attempts. Check GitHub access and try again." >&2
exit 1
