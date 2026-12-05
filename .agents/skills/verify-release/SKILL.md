brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ---
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || name: verify-release
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || description: After a osprey-native release, tests every open issue the release may have fixed against the RELEASED released launcher and host kits, logs the evidence on each issue, and closes only the ones that pass. Use after a release goes live, or when the user says "verify the release", "close fixed issues", or "check tickets against the release".
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ---
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || # Verify Release
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || Issues close only on evidence from the **released** osprey-native. A dev build, local `target/` binary or locally built kit proves nothing: its evidence is void and the issue stays open.
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ## 1. Install the release
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ```
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || V=$(gh release view --json tagName -q .tagName | sed 's/^v//')
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || || brew install nimblesite/tap/osprey-native
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ```
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || On Windows: `scoop bucket add nimblesite https://github.com/Nimblesite/scoop-bucket`, then `scoop update osprey-native`. The launcher fetches its host kits from the `v$V` release ([NATIVE-KIT-PIN]). **Prove what you're testing:** `$(brew --prefix)/bin/osprey-native --version` must report `$V`. Use that absolute path for every run, never a bare `osprey-native` from `PATH` or a kit built here. On a mismatch, 🛑 stop and report.
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ## 2. Collect candidates
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || Open issues touched since the previous tag: those referenced in PRs or commits between the two tags (`git log v<prev>..v$V`, `gh pr list --state merged --search "merged:>=<prev-date>"`), plus any open issue whose area the diff touched. Skip nothing because it looks unrelated.
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ## 3. Test each issue against the release
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - Reproduce using the issue's own **Steps To Reproduce** and acceptance criteria, exactly, with the released launcher and host kits.
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - Run the pinning test named in the fix PR, and confirm it exists on the release tag (`git show v$V:<path>`). No pinning test means the fix isn't verified: write one, land it through the `release` skill, and leave the issue open.
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - Repeat with permutations: the original input plus variants (other inputs, edge sizes, platforms) where the issue allows.
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ## 4. Log evidence on the issue (always, pass or fail)
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ```
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || gh issue comment <n> --body-file <file>
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ```
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || The comment holds:
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - **Version tested:** the pasted version proof from step 1, OS, and install channel
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - **Steps:** the exact commands and UI actions
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - **Inputs:** the repo or fixture, and its commit
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - **Observed:** the actual output, figures and screenshots, not "works"
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - **Verdict:** ✅ fixed in X.Y.Z / 🔴 still reproduces in X.Y.Z
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || ## 5. Close or keep
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - ✅ Close only when every step passed on the released version: `gh issue close <n> --reason completed`.
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - 🔴 Keep it open, add the `regression` label if the issue was said to be fixed, and feed it into the next `release` loop.
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || - ❌ Closing via PR keywords, closing without a version-stamped evidence comment, or closing on a dev build's result.
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || Pi agents may run repros; their evidence counts only after you rerun it yourself on the released launcher and host kits (see `release` → Pi agents).
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || 
brew trust --formula nimblesite/tap/osprey nimblesite/tap/osprey-pkg nimblesite/tap/osprey-native
brew upgrade nimblesite/tap/osprey-native || Report: version tested, issues closed, issues still open with the reason.
