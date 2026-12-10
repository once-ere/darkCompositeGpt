#!/bin/bash
# Run from any directory with:
#   /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/auto_push_every_60s.sh
# Stop it with Ctrl-C.
#
# Every minute this script commits and pushes changes under research/dark_spinor
# and the three project hard-rules files to the requested repository. Path-limited
# commits keep unrelated staged files out. It never force-pushes. Git credentials
# and user.name/user.email must be configured.

set -u

PROJECT_ROOT="/Users/nsh/Developer/github/darkCompositeGpt"
REMOTE_URL="https://github.com/once-ere/darkCompositeGpt.git"
SYNC_PATHS=(
  research/dark_spinor/auto_push_every_60s.sh
  research/dark_spinor/code
  research/dark_spinor/results
  research/dark_spinor/handoffs
  research/dark_spinor/lord_section4_erratum.md
  research/dark_spinor/lord_section4_erratum.tex
  research/dark_spinor/lord_section4_erratum.pdf
  research/dark_spinor/lord_section4_erratum_provenance.md
  research/dark_spinor/lord_section4_erratum_provenance.tex
  research/dark_spinor/lord_section4_erratum_provenance.pdf
)

cd "$PROJECT_ROOT" || exit 1

branch_name="$(git branch --show-current)"
if [ -z "$branch_name" ]; then
  printf '%s\n' "Auto-push stopped: this checkout has no current branch."
  exit 1
fi

if ! git config user.name >/dev/null || ! git config user.email >/dev/null; then
  printf '%s\n' "Auto-push stopped: configure Git user.name and user.email first."
  exit 1
fi

while true; do
  if ! git add -- "${SYNC_PATHS[@]}" 'NEW HARD RULES.md' 'NEW HARD RULES.tex' 'NEW HARD RULES.pdf'; then
    printf '%s\n' "Could not stage the dark-spinor project files; retrying in 60 seconds."
    sleep 60
    continue
  fi

  if git diff --cached --quiet -- "${SYNC_PATHS[@]}" 'NEW HARD RULES.md' 'NEW HARD RULES.tex' 'NEW HARD RULES.pdf'; then
    printf '%s\n' "No dark-spinor project changes to commit."
  else
    commit_time="$(date -u '+%Y-%m-%d %H:%M:%S UTC')"
    if ! git commit --only -m "Auto-sync dark-spinor research ($commit_time)" -- "${SYNC_PATHS[@]}" 'NEW HARD RULES.md' 'NEW HARD RULES.tex' 'NEW HARD RULES.pdf'; then
      printf '%s\n' "Commit failed; retrying in 60 seconds."
      sleep 60
      continue
    fi
  fi

  if ! git push "$REMOTE_URL" "HEAD:refs/heads/$branch_name"; then
    printf '%s\n' "Push failed; retrying in 60 seconds."
  fi
  sleep 60
done
