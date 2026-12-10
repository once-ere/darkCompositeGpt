# How to publish this project to GitHub

This guide explains the two shell scripts in plain language. Both send the dark-spinor project files to the `main` branch of `https://github.com/once-ere/darkCompositeGpt.git`. You do not need to create a branch, compare branches, or open a pull request.

## The short version

Open Terminal and enter:

```sh
cd "/Users/nsh/Developer/github/darkCompositeGpt"
./push_to_main.sh
```

That publishes immediately, then checks again every 60 seconds. To publish just once, run:

```sh
./push_to_main.sh --once
```

The older, descriptive launcher name also starts the same repeating loop:

```sh
cd "/Users/nsh/Developer/github/darkCompositeGpt"
./auto_push_every_60s.sh
```

The repeating script occupies that Terminal window while it runs. Press **Control-C** in that window to stop it. It publishes immediately when started, then waits 60 seconds between later checks.

## Which script should I use?

| What you want | Run this |
| --- | --- |
| Publish now and keep publishing every 60 seconds | `./push_to_main.sh` |
| Publish the current files once | `./push_to_main.sh --once` |
| Start the same repeating loop by its descriptive name | `./auto_push_every_60s.sh` |

Use `--once` for a single upload. Run without an option when you want automatic publishing to continue until you stop it.

## What `push_to_main.sh` does

This is the publisher. By default, it repeats the following cycle until you press **Control-C**. With `--once`, it does the cycle a single time and exits:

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

That is all that is needed for GitHub. The changes are already on `main`; there is no Compare button, pull request, merge, or extra approval step to complete. If the script says that the files already match `main`, there was nothing new to upload. If you started the repeating mode, press **Control-C** after seeing the successful publish line when you only wanted this one upload; otherwise leave it running for future changes.

If you have another, separate local clone of this destination repository and want those files in that clone, open Terminal in that separate clone and run `git pull origin main`. Do not run that command in the current project folder as currently configured: its existing `origin` points to a different repository. The publishing script avoids that mismatch by using the requested GitHub address explicitly.

For future changes, edit the files in this project folder. If the repeating script is running, it will pick them up on its next cycle. Otherwise run `./push_to_main.sh --once` for one publish, or start the repeating loop again. The script reads current local files, including edits that have not been committed in this folder, and makes a new commit on destination `main`.

## What the 60-second script does

The top-level `auto_push_every_60s.sh` is a compatibility launcher for `push_to_main.sh`; both names start the same loop. The publisher runs immediately, waits 60 seconds, then repeats. It publishes to **main**.

Keep the Terminal window open while it runs. You will see either a successful publish or a message that there was nothing new. If a push fails because GitHub access is temporarily unavailable, it reports the failure and tries again after 60 seconds. Press **Control-C** once to stop the loop. Closing that Terminal window also stops it. It does not run in the background after you stop or close it. To request a single cycle through either launcher, add `--once`.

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
| Repeating script reports a failure | Stop it with **Control-C**, read the error from the publisher, fix sign-in or access, and start it again. |

## The old research branch

An earlier version of this work was also pushed to another branch. The current publishing scripts do not use it. The requested project files are on `main`; you do not need GitHub's Compare/Pull Request screen.
