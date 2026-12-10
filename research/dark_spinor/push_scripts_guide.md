# How to publish this project to GitHub

This guide explains the two shell scripts in plain language. Both send the dark-spinor project files to the `main` branch of `https://github.com/once-ere/darkCompositeGpt.git`. You do not need to create a branch, compare branches, or open a pull request.

## The short version

Open Terminal and enter:

```sh
cd "/Users/nsh/Developer/github/darkCompositeGpt"
./push_to_main.sh
```

That publishes once. To keep checking for changes and publishing them automatically every minute, run:

```sh
cd "/Users/nsh/Developer/github/darkCompositeGpt"
./auto_push_every_60s.sh
```

The repeating script occupies that Terminal window while it runs. Press **Control-C** in that window to stop it. It publishes immediately when started, then waits 60 seconds between later checks.

## Which script should I use?

| What you want | Run this |
| --- | --- |
| Publish the current project files once | `./push_to_main.sh` |
| Keep publishing new changes every 60 seconds | `./auto_push_every_60s.sh` |

Use the one-time script for normal updates. Use the repeating script only while you are actively making changes and want them sent regularly.

## What `push_to_main.sh` does

This is the one-time publisher. It does the following:

1. Checks that Git is installed and that this computer has a Git author name and email configured for the project.
2. Downloads a temporary, clean copy of the latest `main` branch from the exact GitHub address above. This copy is made in a temporary folder, so the script does not switch the branch or rewrite the files in your current Terminal folder.
3. Copies the dark-spinor research folder, the project's `NEW HARD RULES` files, and the two publishing scripts into that clean copy.
4. Leaves the destination's existing files, including its `LICENSE`, in place.
5. Makes a Git commit in the temporary copy and sends that commit directly to GitHub's `main` branch.
6. Prints the commit ID and a link to the `main` branch when the upload succeeds.

The script sends the project deliverables. It does not send unrelated papers, notebooks, personal files, or unrelated removals currently visible in the local working folder. It also omits macOS `.DS_Store` files, Cargo's generated `target` build folders, and the unrelated copied ignore file at the top of `research/dark_spinor`. It keeps the Rust crate's own `.gitignore`.

The script makes no change to your current branch or Git remote setting. It does not force-push. If someone updates `main` while the upload is in progress, it fetches the new `main` and retries. If Git cannot combine the two updates safely, it stops and reports that; your source files remain in the project folder, so you can run the script again after the conflict is addressed.

## What to do after the one-time script finishes

Wait until Terminal prints a line like `Published commit 0a5613e to main` and then shows the GitHub link. Open that link, refresh the page, and check that the branch selector says **main**. The project files are under `research/dark_spinor`; the project rules are named `NEW HARD RULES.md`, `NEW HARD RULES.tex`, and `NEW HARD RULES.pdf` at the top level.

That is all that is needed for GitHub. The changes are already on `main`; there is no Compare button, pull request, merge, or extra approval step to complete. If the script says that the files already match `main`, there was nothing new to upload.

If you have another, separate local clone of this destination repository and want those files in that clone, open Terminal in that separate clone and run `git pull origin main`. Do not run that command in the current project folder as currently configured: its existing `origin` points to a different repository. The publishing script avoids that mismatch by using the requested GitHub address explicitly.

For future changes, edit the files in this project folder and run `./push_to_main.sh` again. The script reads the current local files, including edits that have not been committed in this folder, and makes a new commit on destination `main`.

## What the 60-second script does

The top-level `auto_push_every_60s.sh` is a small launcher. It starts `research/dark_spinor/auto_push_every_60s.sh`, which runs the one-time main publisher immediately, waits 60 seconds, then repeats. It therefore publishes to **main**, not to `codex/dark-spinor-research`.

Keep the Terminal window open while it runs. You will see either a successful publish or a message that there was nothing new. If a push fails because GitHub access is temporarily unavailable, it reports the failure and tries again after 60 seconds. Press **Control-C** once to stop the loop. Closing that Terminal window also stops it. It does not run in the background after you stop or close it.

## GitHub sign-in and author name

GitHub requires write access to this repository. If Terminal asks you to sign in, complete the sign-in using your usual GitHub credential helper or SSH/keychain setup. Never put a password or access token into either script.

The current project already has a Git author name and email configured. If you use another checkout and the script reports they are missing, configure them in that checkout with:

```sh
git config user.name "Your Name"
git config user.email "your-address@example.com"
```

Use the name and email you want shown on commits. These settings identify the commit author; GitHub authentication separately determines whether the upload is allowed.

## If something goes wrong

| Terminal message or situation | What it means and what to do |
| --- | --- |
| `The project files already match main` | Nothing was new, so no commit or upload was needed. |
| GitHub asks you to sign in or says permission denied | Sign in with an account that can write to `once-ere/darkCompositeGpt`, then rerun the script. |
| `Set Git user.name and user.email` | Configure the two author settings shown above, then rerun it. |
| A connection or clone error | Check the network and GitHub access, then rerun it. |
| `A main-branch conflict needs review` | The destination changed in a way Git could not safely combine. No force-push happened. The original project files remain available; rerun after the conflicting destination change is resolved. |
| The 60-second script keeps reporting a failure | Stop it with **Control-C**, read the error from the one-time publisher, fix sign-in or access, and start it again. |

## The old research branch

An earlier version of this work was also pushed to `codex/dark-spinor-research`. The current publishing scripts do not use that branch. The requested project files are now on `main`; you can ignore the old branch and do not need GitHub's Compare/Pull Request screen.
