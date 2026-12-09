# Epics

The work by epic and task. An epic has a branch (`e1-words`), made from
main; a task a branch of its own (`e1t7-words`) from the epic's, or from
the task before it while that one is unmerged; a sub-task, a follow-up of
its task, `e1t6s2-words`. A task merges into its epic's branch, the epic
into main. The ids live here and in the branch names alone; anywhere else
the work is named in words with its date.

| Epic | Name | What it holds |
|---|---|---|
| E1 | A sister app's week | What an islands app on this stack built in the week to 2026-11-29, applied here: the tasks below |
| E2 | Upkeep | Audits, upgrades and the Macs' tools that came up after the first epic: the tasks below |

## E1: a sister app's week

Its first six tasks were merged into main before the epic had a branch
(2026-11-29 and 11-30).

| Task | Stage | What | Merged |
|---|---|---|---|
| E1t1 | Merged | Gradle 9.9.2 (four High advisories), AGP 9.3.3, uuid 1.29.2 | 2f26572 |
| E1t1s2 | Merged | uuid 1.29.3, two weeks old on 2026-12-01, in both locks that hold it | 66c4ee0 |
| E1t2 | Merged | `brace-expansion` held at 5.0.13 by an npm override until 5.1.0 is two weeks old | ed605d3 |
| E1t2s2 | Merged | The override at 5.1.0, two weeks old on 2026-12-07, not dropped: npm would take 5.1.4 of that day; cross-spawn's two new advisories and minimatch's low one on the dependency list; merged through `e2-upkeep`, the epic's branch deleted 2026-12-03 | e9921e4 |
| E1t3 | Merged | Each indexable page its own absolute canonical; the 192px icon linked | 091ab7b |
| E1t3s2 | Merged | After a move in place and after Back, the head's canonical and `og:url` the page shown, not the first one loaded: htmx's partials, from an islands app on this stack (2026-11-30) | 817052d |
| E1t3s3 | Merged | No empty `<!>` in the head after a move to a page with no canonical, the partial's exact content tested, and a guard: the canonical and `og:url` written in the layout alone (2026-12-01) | a620750 |
| E1t4 | Merged | The page's region an Alpine root, so the first page's region is let go as it leaves; its memory test | 0b00ec4 |
| E1t5 | Merged | A lazy island's chunk refused once wakes it after a move home: its test | 09cedc8 |
| E1t6 | Merged | The home page's `WebSite` JSON-LD; `/sitemap.xml`; production's `robots.txt` naming it; one list of public pages | a1c4756 |
| E1t6s2 | Merged | Every absolute address one way (`absolute`), guarded; production refuses to boot on the template's domain | afe069f |
| E1t7 | Merged | Go-live: Search Console, the sitemap submitted, Bing, PageSpeed, in production's deploy doc; the epics' ids guarded | 74219ea |
| E1t8 | Merged | A long-files guard: 800 lines before the tests, the long ones named with their reason | 7b9f596 |
| E1t9 | Merged | Keeping the test Mac awake during long runs: in the maintainer's own file, kept out of git | none, no commit |

## E2: upkeep

| Task | Stage | What | Merged |
|---|---|---|---|
| E2t1 | Merged | An SEO audit of the starter, read-only: 0 Critical, High or Medium, 5 Low (`.claude/seo.md`, Last audit) | none, a report |
| E2t1s2 | Merged | The audit's five Lows fixed: an https host refused otherwise, http to https at go-live, the sign-in linked from every page, the noindex comments, the home title's tagline | d8061e3 |
| E2t1s3 | Merged | The header's sign-in left out of pages that know their visitor is signed in | c609a0d |
| E2t2 | Merged | The docs' lines that call Java 27 a Mac's default, since the Macs keep Java 21 alone (2026-11-30) | d599db4 |
| E2t3 | Merged | Android's activity library 1.10.1 to 1.13.0: its edge-to-edge now follows a configuration change itself, and a test of Back, rebuilt in 1.12 | bec9a06 |
| E2t4 | Merged | A note to the sister app's session: its own edge-to-edge call under activity 1.13 | none, a message |
| E2t5 | Waiting | Loco 1.4.0, two weeks old on 2026-12-14 | |
| E2t6 | Merged | The start page offline: the manifest's `ACCESS_NETWORK_STATE`, so the webview knows it is offline and says "No internet connection"; its test starts the app offline | 7c7255c |
| E2t7 | Merged | Cross-site posts refused by tower-http's `CsrfLayer` on every route, the `Origin` checked where an old browser sends no `Sec-Fetch-Site`, in place of the extractor; tower-http 0.7.1 (2026-12-01) | 5d90a51 |
| E2t8 | Merged | The advisories checked with every suite run: `cargo audit` over the three locks and `npm audit` (2026-12-01) | fe6db48 |
| E2t9 | Merged | The throwaway site's build, start and stop in one file, `e2e/lib/site.sh`, for the browser lanes and the scan (2026-12-01) | 0fabdf8 |
| E2t9s2 | Merged | A security scan of the throwaway site: ZAP's baseline, Nuclei, and our own forged cross-site posts, each with the answer it must get (2026-12-01) | d6b214b |
| E2t9s3 | Merged | The README names the cross-site check, the advisories and the scan (2026-12-01) | 8f203a8 |
| E2t10 | Merged | The December upgrades, every release two weeks old: nix, Tauri, thirtyfour, axe-core, lifecycle; the majors nix 0.32 and AGP 9.5 each a commit of its own. Held with Loco: sha2 0.11 and rand 0.10 (a second copy beside Loco's), axum-test 21 and validator 0.21 (Loco requires 17 and 0.20; neither builds) (2026-12-01) | 89d27ad |
| E2t11 | Merged | sqlx 0.9.1, and `close_stuck` gone with the bug it worked around; htmx 4.0.2 with its two extensions; Tauri 2.12.7. On the maintainer's word a day before two weeks (2026-12-01) | 411762b |
| E2t12 | Merged | The skills' copies brought up to the maintainer's (test-coverage, tools, deps-upgrades, seo-audit, review, ux-audit, deps-check), `/deps-align` added; the coverage and tools lists given the security scan, the throwaway site and cargo-audit (2026-12-01) | 1df0683 |
| E2t13 | Merged | The template's leftovers from a check of it as a template: the site's language one constant (`LANG`), guarded; the hex colours guarded against the stylesheet; the app's link schemes a call, a mail and a text, the two messengers gone; the start list given the README, the licences, `SECURITY.md`, the audits' records and the name guards; the island collector's lines moved to tried-and-dropped (2026-12-01) | 493e1af |
| E2t14 | Merged | `libsqlite3-sys` 0.40.0 (SQLite 3.54.1), so RUSTSEC-2026-0459's exception goes: sqlx 0.9.1 allowed it, the lock had not moved (2026-12-02) | 0e21778 |
| E2t15 | Merged | The utilities and offsites lists (`.claude/utilities.md`, `.claude/offsites.md`), the utilities log, the two skills' copies (2026-12-02) | d0179aa |
| E2t15s2 | Merged | Both skills' copies compare two projects alone, as the maintainer's own do since the same day; the utilities list in their new shape, no log (2026-12-02) | 4db49dd |
| E2t16 | Merged | The security scan signed in and attacking, ZAP's own plan in place of the baseline, as an islands app on this stack runs it; a name too long for the system answered with the 404, not a 500 (2026-12-02) | 40de956 |
| E2t16s2 | Merged | ZAP reaches the signed-out pages and their forms (`/forgot`, `/reset`, `/verify`, their posts), sent first by its `requestor`: a signed-in visitor's `/login` links none, so the scan reached 18 routes, now 24; Spring4Shell on `/register` a false positive, the refused form's 400 (2026-12-07) | 979bb82 |
| E2t16s3 | Merged | The scan gives a verdict: the forms' own bucket raised for the run, since kept it refused 1,149 of ZAP's attacks; Nuclei drops a host after 100 network errors, not 30, since a few timeouts in Docker's proxy dropped the site in 3 of 4 scans (2026-12-07) | 80429b0 |
| E2t17 | Merged | The browser tests' bar named `high` (`all` its alias) and a full run's script over both Macs in three rounds (2026-12-02) | 0036222 |
| E2t18 | Merged | The hand-written scripts' guards, the JS helpers' unit tests in Node, `npm test` and `format:check`, the testing doc's sections for them (2026-12-02) | 4795747 |
| E2t19 | Merged | Every Alpine expression in the views checked by the CSP build's own parser in Node, so one it refuses fails the lint, not a browser (2026-12-02) | a3be4dc |
| E2t20 | Merged | ESLint over the hand-written JS and the JSON, beside the stylesheet's (2026-12-02) | 14a6d21 |
| E2t21 | Merged | The iOS app's lanes, the iPhone's and the iPad's, as an islands app on this stack runs its own; an app's lane refused beside other lanes, its build stopped with it (2026-12-02) | 8a4f533 |
| E2t22 | Merged | Small leftovers of the template's check: `security.txt`'s language from `LANG`, guarded; a stale line on islands; Tauri's template's unused JUnit and Espresso; Loco's `testing-core` in place of `testing` (2026-12-02) | bd39895 |
| E2t23 | Merged | Names composed (NFC) and addresses' domains in ASCII when saved and looked up, so a pasted look-alike is the same name or address, as an islands app on this stack reads them; passwords as typed (2026-12-02) | 9449b67 |
| E2t24 | Merged | A loading bar while a page moves in place, Back and Forward included, and a line when it did not load in place of the plain load, as an islands app on this stack shows them (2026-12-02) | 34d3b03 |
| E2t25 | Merged | The first admin made through a one-time link the command line prints, no password on the command line; the task's welcome mail sent before its process ends (2026-12-02) | 5ddae69 |
| E2t26 | Merged | The async patterns written down (`docs/async.md`), and the WASM's budget, today's sizes measured once (2026-12-02) | 153c6f1 |
| E2t27 | Merged | The deploy docs' gaps from comparing them with an islands app on this stack's: the database kept and rolled back with the binary, its rollback rehearsed at go-live, its integrity checked as the service user, nightly encrypted backups pulled off the box with a dated restore, the certificates' end dates, the origin key's file checked, the journal's oldest line, an uptime monitor, last night's restart proved, the box's disk and updates (2026-12-02) | 6cb5580 |
| E2t28 | Merged | The store docs' gaps: the first App Store build's certificate and profile, the reviewer kit as steps, the end dates to watch; Play's upload and pre-launch report, a lost upload key's reset, production's asset links naming Play's key alone (2026-12-02) | 424eaf0 |
| E2t29 | Merged | A lane that ends while `lanes_running` reads it no longer stops run.sh, a lane or the scan without a word, from a finding another app on this stack relayed (2026-12-02) | fbe280f |
| E2t30 | Merged | The whole project's review, auth and security: a password set in one write with what it ends, a session opened only for the password checked, the code step in one write, reset and verification tokens kept as digests, a link mailed at most once in 30 minutes, a sign-up's error no longer "check your mail", an upload's own time limit, the mails naming the app (2026-12-05) | afb6933 |
| E2t31 | Merged | The review's islands, accessibility and look findings: a gateway's page never empties the region, a kept form keeps its focus, the refused field focused and marked on every form, the deletion's refusal on the page, the page's background and every colour a role, one shape for the buttons and one look for a label, the shrink's hold in the busy look and per form, `Navigation` first in the body, the glue's `hx-query` (2026-12-05) | 2b45928 |
| E2t31s2 | Merged | The review's test of the shrink's hold per form: two forms on one page, a large picture in one and a small one in the other, each marked by its own run and released by it, the large one shrunk into its field; red on the hold counted for the whole page (2026-12-07) | 8f28072 |
| E2t31s3 | Merged | The review's finding on the deletion sent after its fifteen minutes ran out: refused, its dialog opens again by itself, its line and the password field in it, focused, opened by `Navigation`'s dialogs, never Alpine; its browser test red first (2026-12-07) | 42a11af |
| E2t31s4 | Merged | The full bars' failures at ef52706 (2026-12-08): the 404/500/403 test's faked pages keep the app's headers (a page naming no build loads plainly since the review's islands fix); the lost move's line marked by the page itself, shown shorter than a poll (6/6 green in Chrome). iOS fires no `beforeunload`, so a page being left showed the not-loaded line: the line now waits 250 ms and `pagehide` hides it (the maintainer's pick; a slow next page still shows it until it arrives, probed in the iPhone Simulator). The late-failure test's two quick taps lost the first click on android-tablet: Home pressed once the link's request is on its way | af3c186 |
| E2t31s5 | Merged | An address typed on iOS while Back's page waits (2026-12-08, the review of E2t31s4): Back's plain load after no answer took the visitor back from it (probed in the iPhone Simulator); it now waits as the line does and `pagehide` calls it off (the maintainer's pick) | 0c32511 |
| E2t32 | Merged | The review's guards and scripts findings: the page CSP pinned whole, every page's name a `pages` constant, one escape, one FNV, one wait in words, the security contact's domain read as the host's, the avatar's address and a route's log line in one place each; run.sh's summary counts what never ran, a refused lane shows no old counts, a stopped lane ends its tests; the scan's forged post fails on a 5xx (2026-12-05) | 035683e |
| E2t32s2 | Merged | A lane stopped by TERM, run once (the review's finding, coded and never run): its tests, site, Mailpit and driver ended, but the browser the driver had started ran on; the driver now ended with its process tree (2026-12-07) | 773ca5f |
| E2t33 | Merged | The review's test findings: one list of every page for the page-wide checks, the HTTPS cookie read and the boot's call pinned, the harness's own tests in every run, the code's renewal, the auth bucket on all nine posts, a picture two accounts show, the streak's restart and the purge, a picture turned by its EXIF, the files' cache and bucket, the glue without htmx; the account's problems in one match, the settings read in place, 20 browsers listed, indexes for the avatar and an account's rows, the avatar's hash off the async threads (2026-12-05) | 22898f6 |
| E2t34 | Merged | The review's docs findings: Node and `npm ci` named for the suite, the versions, the profiles, the islands that ship, the colour roles, six configs, the body limit, `HOST`, the deploy docs' shared bullets and staging's `stg.` host, the security page's advisories, helpers and uploads, the config comments, the review and coverage lists (2026-12-05) | 634ec0a |
| E2t35 | Merged | The epics' rows brought up to date; Leptos's double `.wasm` download in Safari, closed upstream as not planned, on the dependency list (2026-12-07) | 99b7897 |
| E2t36 | Merged | Android's activity remade by a display-size change leaves one page: the old webview destroyed in `onDestroy`, which Tauri leaves running (tauri #16668), as an islands app on this stack does; its test on the app lane (2026-12-07) | 2568de4 |
| E2t36s2 | Merged | The app lane's settings tests start from Android's own text size, Bold text and display size: a failed test's last step, setting one back, was lost when the emulator stopped right after, and a text size of 1.3 left behind failed every later run (2026-12-07) | 8891192 |
| E2t37 | Merged | The loopback rule kept through `nftables.service`'s start, reload and stop, each a flush of every table: a drop-in loads it again, the boot's unit started at once, never a stop of the service on a shared box; in the three deploy docs, as an islands app on this stack keeps its own (2026-12-07) | 8f365e3 |
| E2t38 | Merged | Android's text size and Bold text followed in place, the page kept: `fontScale` and `fontWeightAdjustment` in the activity's `configChanges`, the webview's text zoom set at the change; a guard in the app's tests and two tests on the app lane, as an islands app on this stack (2026-12-07) | 10d7d5e |
| E2t39 | Merged | serde_json 1.0.157 at once for RUSTSEC-2026-0650 and -0649 (`cargo audit` red on all three locks before it); regex 1.13.2, AGP 9.5.2 and lifecycle-process 2.11.1, two weeks old; as an islands app on this stack took them (2026-12-07) | f93762f |
| E2t40 | Merged | Caddy passes `CF-Connecting-IP` on only from Cloudflare's addresses (`cloudflare_peer`), so a process on the box holding the origin key no longer picks its own bucket; in the three deploy docs and the security page, as an islands app on this stack after its audit (2026-12-07) | 23d1a67 |
| E2t42 | Merged | The site's approach named once: a hypermedia-driven application (HDA), a boosted MPA, in the README's introduction, used in CLAUDE.md, with its decision; and the rule for a full load, only where something outside the region must change or no page came, in the architecture's moves in place; as an islands app on this stack (the maintainer's call, 2026-12-07) | 42add06 |
| E2t42s2 | Merged | The README's introduction without the decision's attribution, which lives in the decisions alone, and "their region" for "parts", as the starter swaps (2026-12-07) | 17ee0b2 |
| E2t45 | Merged | One iPad web lane, the Air upright, as an islands app on this stack has it (the maintainer's go, 2026-12-08, every project the same): `ipad` and `ipad-low`, the 13-inch's, gone (`Browser::Ipad` with them), `ipad-low`'s device none of iOS 17.5's; `run.sh` refusing the two names; the 2026-10-29 lanes decision noted as replaced | 0479bc4 |
| E2t46 | Merged | The app installs from iOS 26, Android 15 (API 35) and macOS 14.5, as an islands app on this stack has it (the maintainer's go, 2026-12-08): `tauri.conf.json` and the generated projects alike, two tests in the app's lib.rs holding them | 670268c |
| E2t46s2 | Merged | Android's Bold text read without its check for Android 11 and older, which the Android 15 floor never runs (2026-12-08) | 9b07931 |
| E2t47 | Merged | The low bar's desktop browsers refused off their floors, Chrome 124 and Firefox 128 read from the binary's `--version`, as an islands app on this stack has it (the maintainer's go, 2026-12-08); a test in `tests/scripts.rs` | ef8420e |
| E2t47s2 | Merged | The test of a lane ending while `lanes_running` reads it calls the function plainly, not inside `$(…)`, where it passed without the `lsof` guard (probed), as an islands app on this stack fixed it (2026-12-08) | 58334f3 |
| E2t48 | Merged | The template named OxIsle, only Rust and the islands in its name (the maintainer's call, 2026-12-08); the README cut to Laravel's shape, its tables moved to the architecture and development docs; GitHub's rename and the folders' next | 652e697 |
| E2t48s2 | Merged | The folders follow the name: the test machine's repo and results log as `oxisle-ci`, the local rules' paths and the utilities skill's example with them; the maintainer's folder and the development Mac's checkout moved at the session's end (2026-12-08) | 69eb85d |
| E2t48s3 | Merged | The README's motivation back as "Why OxIsle", after About: one compiler from the database to the app, the JavaScript there is (htmx, Alpine's CSP build, two helpers typed with JSDoc and checked by TypeScript), no Node in the build, built first in a larger app; the C toolchain and the mail catcher in the first run, prerequisites and security in the docs table, a security section; the stack line dropped (2026-12-08) | a21838e |
| E2t48s4 | Merged | The AI skills listed in `docs/skills.md`, a row each, guarded against the folders; the README's docs table with it, one-job and tried-and-dropped (2026-12-08) | 906ada9 |
| E2t49 | Merged | The secrets' examples written as an islands app on this stack has them: a comment above each mail variable naming its deploy doc, staging's empty values `replace_me` like the others (2026-12-08) | c155090 |
| E2t50 | Merged | Every address constant a mounted route, and every redirect to one, as an islands app on this stack checks them (2026-12-08): a request test reading the constants from the source, a guard on literal redirects; the sign-in lands on `home::PATH` | 3371d3b |
| E2t51 | Merged | A guest's pages, as an islands app on this stack has them (2026-12-08): `Guest` sends a signed-in person from the sign-in and the sign-up to the account, the "You're signed in" page gone; a canary over the guest pages | aeda7a9 |
| E2t52 | Merged | A sign-in leads back to the page that sent it, as an islands app on this stack has it (2026-12-08): a 15-minute cookie set where a page load is refused for want of a session, the site's own path alone, used once, taken away at a sign-out and the account's deletion | f29b9ef |
| E2t53 | Merged | A stop waits for the work after the answer, as an islands app on this stack does (2026-12-08): `after::spawn` on tokio-util's `TaskTracker`, `App::serve` waiting 15 s, the mails and the uploads' turn through it, a mail 5 s at most, a guard on a bare spawn; `TimeoutStopSec=135` in the three units (each server's unit edited by hand) | 5fe455e |
| E2t54 | Merged | Secrets kept out of the logs, as an islands app on this stack keeps them (2026-12-08): a `Password` type with a redacted `Debug`, a hand-written `Debug` on `Signed` and the token holders, guarded; `Serialize` dropped from the starter's login, register and reset params | a27e0d1 |
| E2t55 | Merged | A refused field asserted in one place, as an islands app on this stack does (2026-12-08): `assert_field_refused` and `assert_none_refused` in the request tests' helpers, the refusal tests moved onto them | e49ffcf |
| E2t56s1 | To merge | The browser tests aligned with the sister projects' (2026-12-09), `run.sh`'s refusals and names: every refusal's doc pointer real, the dropped iPad's names gone, a half refused beside `E2E_LANES`, bash below 4 refused, lanes started by the script's path, every refusal's reason in the summary; the floors written outside the test docs; the Chrome lane and its command in `CLAUDE.md`; the 13-inch iPad decision says one project keeps its lane | — |
| E2t56s2 | To merge | `run.sh`'s waits: the build guard seeing a running scan, "did not run" in the summary, the Simulator's boot held to a time limit, the emulator's wait ended when it exits | — |
| E2t56s3 | Testing | The harness's sessions: a hung session's browser ended, a broken lane listing the tests it never ran, a time limit on a session's opening and its driver requests, `engine.txt` | — |
| E2t56s4 | Planning | Scripts tests: the desktop floor's refusal run, the low Android lanes' "not 124", every bar's real lanes once, an open Safari stopping its lane alone, a build refused beside a run going, a taken port refused before the build | — |
| E2t57s1 | Planning | The app's start page script a file of its own, linted and unit-tested: the network's return asks at once, a silent check cut at its limit; Retry draws its press on iOS | — |
| E2t57s2 | Planning | The Android app's in-page scripts files of their own, not Kotlin strings, unit-tested; the page told its bars' room under webview 144 | — |
| E2t57s3 | Planning | The apps: a renderer crash survived, the iPhone following Dynamic Type up to the largest normal size, no pinch in the apps' pages | — |
| E2t57s4 | Planning | App tests: Retry tapped, a new tab's link to the system, another scheme opening nowhere, a turn keeping the page, the page clear of the bars, another site's link on Android | — |
| E2t57s5 | Planning | App lanes' runs: iOS in a second checkout beside Android's, the app started twice before the tests and its crashes read | — |
| E2t57s6 | Planning | App lanes on a release build, opt-in (`E2E_APP_RELEASE=1`), run only when the maintainer calls the app lanes (the maintainer's call, 2026-12-09); its go to come | — |
| E2t58s1 | Planning | The scan's config: docker pulls by digest in the prerequisites, the local `.DS_Store` false positive in ZAP and Nuclei, Nuclei's `exclude-templates` key; its go to come | — |
| E2t58s2 | Planning | `scan.sh`: the signed-out forms scanned signed out, POST /login attacked, Nuclei's lost requests counted, a form never posted failing the run, forged posts surviving a dead site with a time limit, Nuclei's container removed on a stop, shellcheck in the lint; its go to come | — |
| E2t58s3 | Planning | The scan's scripts tests: the old bash, refusals before the build, its ports none of the lanes', the bucket raise, the 5xx count, Nuclei's findings and lost requests, the forged posts' and ZAP's verdicts; its go to come | — |
| E2t44 | Merged | The low bar's desktop Chrome 124 in place of 114, as an islands app on this stack has it (the maintainer's call, 2026-12-08, every project the same): 114 drew no ring nor backdrop, and it was no longer on the test machine; the Back test allows Chrome 124's plain-text style, which the CSP refuses | 27c058f |
| E2t43 | Merged | Data answered only where a browser's or a platform's API asks for it: the files that may answer JSON listed with their reasons, none of the islands reading it, guarded (`data_answers_stay_in_their_homes`, red on a probe first); the review list's hypermedia row naming them and the full loads' home; as an islands app on this stack (2026-12-07) | 744411d |
| E2t42s3 | Merged | The README's introduction says the site has the feel of an SPA, as the repo's About line does (2026-12-07) | 86c81f8 |
| E2t41 | Merged | Android's Bold text drawn by the site: the app's word at the end of the webview's user agent, `data-bold-text` on `<html>`, every weight a step up, the open page marked at the change; guarded, a request test, the app lane's Bold text test; the iPhone's next, as E2t41s2 (2026-12-07) | f3118a8 |
| E2t41s2 | Merged | The iPhone's Bold text needs no plugin: its WebKit draws the system font's text bolder by itself (the Simulator's Safari, Bold Text off and on); the decision and the architecture say so, and that it holds while the site keeps the system font (2026-12-07) | 48859f6 |
| E2t41s3 | Merged | The iPhone app itself checked under Bold Text, its page bolder by WebKit alone; the decision says so (2026-12-07) | 2816fc1 |
