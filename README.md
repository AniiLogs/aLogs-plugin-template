# aLogs plug-in template

A starting point for an **aLogs plug-in**: a small Rust program, its page and settings page, and a workflow that
publishes a release whenever you raise the version. [aLogs](https://github.com/AniiLogs/aLogs) is the companion app for
the game Aniimo.

## The idea: one core, many plug-ins

aLogs is built as **a core and plug-ins**. The core does the hard, shared work once: it captures the game and shares
the picture, shows notices over the game, gives each plug-in a sidebar entry, a page and a settings tab, starts and
stops it when the plug-in chose (with the game, while its page is open, or whenever aLogs runs), and installs and
updates it from its GitHub releases. A plug-in uses as much of that as it needs, next to the others, without getting
in their way.

Read aLogs' **[Make a plug-in](https://github.com/AniiLogs/aLogs#make-a-plug-in)** first, then
**[docs/plugin-makers.md](https://github.com/AniiLogs/aLogs/blob/main/docs/plugin-makers.md)**, which this template
follows step by step. [Sanctum Helper](https://github.com/AniiLogs/SanctumHelper) is a full plug-in made the same way.

## What's in it

| File | What it does |
| --- | --- |
| `plugin.json` | The plug-in's description: id `example`, version, page, settings page, what it needs, its notice kind. |
| `src/main.rs` | Its program. Reads `--parent` and `--data`, writes `hosted\status.json` (with `time`) every second, picks up `hosted\cmd-*.json` and quits on `quit`, re-reads `settings.json` when it changes, and exits when aLogs is gone. |
| `src/capture.rs` | Reads the header of aLogs' shared game capture (`Local\aLogs.Capture.v2`): the game's size and whether there's a picture. Where to go from there to get pixels is in its comments. |
| `src/notice.rs` | Sends a notice over the game, only while aLogs' `meter\status.json` says it takes notices. |
| `page/index.html` | Its page in aLogs: shows the program's status and has a **Say hello** button (a command to the program). |
| `page/settings.html` | Its tab in General Settings: a greeting and a notices switch, saved into `settings.json`. |
| `page/alogs.js` | The `postMessage` protocol (`state`, `command`, `save`) in a few lines, for both pages. Sets the player's theme on the page. |
| `page/style.css` | aLogs' own look, written with the theme's colours. |
| `CHANGELOG.md` | Its patch notes, a section for each version. aLogs shows them, and the workflow puts them on the release. |
| `.github/workflows/build.yml` | Builds, packs `<id>-<version>.zip` with aLogs' `plugin-pack`, and publishes release `v<version>` on main when the version has no release yet. |

## Make it yours

1. Click **Use this template** (top right on GitHub) to make your own repository. Make it **public**: AniiLogs reads
   the code before approving it.
2. Pick an id: a-z, 0-9 and `-`, at most 32 characters, not `dps` or `leaderboards`. Then rename:
   - `plugin.json`: `id`, `name` (1 to 40 characters), `about`, `exe` (`<id>.exe`) and the notice kind under
     `notices`;
   - `Cargo.toml`: `name` (the program is then `<id>.exe`);
   - `src/main.rs`: `NOTICE_KIND`;
   - the titles in `page/*.html`, and this README.
3. **Choose when it runs** (`runs` in `plugin.json`): this is a rule, not a nicety. Every plug-in's program costs the
   player's PC something, so run it only when it has work to do:
   - `"game"` (the template's): only while the game is open. aLogs starts it when the game's window appears and stops
     it a minute after the window goes. Pick this for anything that only does something while the player plays
     (reading the screen, notices over the game).
   - `"page"`: only while the player is using it. aLogs starts it when they open its page in aLogs and stops it a
     minute after they leave. Pick this for a tool the player opens and works in (an app of its own, a viewer for the
     game's files). It needs its sidebar entry (not `"sidebar": false`).
   - `"always"`: whenever aLogs runs, game open or not. Only for a plug-in that has to keep working in the background
     without the game; most that don't need the game want `"page"`.

   **A plug-in with an interface, or an app of its own,** lives in aLogs like everything else: its name and version in
   the left sidebar, and the right side for its page (`page/index.html`). Put its interface there and choose `"page"`;
   its program may open windows of its own when the page can't hold what it needs. This is how plug-ins look today,
   not a hard rule: if yours needs a richer or different interface, open an issue at AniiLogs/aLogs.
4. **Look and read like aLogs.** These are rules too:
   - **Follow the player's theme.** aLogs has several themes and a custom one, and sends your page the colours of the
     one in use. `page/alogs.js` sets them and `page/style.css` uses them, so this already works: write every colour as
     one of the variables at the top of `style.css` (`var(--panel)`, `var(--text)`, `var(--accent)`…), never as a fixed
     colour. Check your page in **Meadow**, the light theme, as well as in Night.
   - **Write for someone who has never seen your plug-in.** Every setting says what it does, and what happens when it's
     on and when it's off, above or beside the control. Use short, complete sentences and the same word for the same
     thing everywhere. If a friend can't tell what a setting does from its text alone, rewrite it.
   - **Give every version patch notes.** Add a `## <version>` section to the top of `CHANGELOG.md` before each release:
     what is different for the player, under **New**, **Improved** and **Fixed**. aLogs shows it under General Settings ›
     Plug-ins › **Patch notes**, also before the player installs the update. The build fails without it.
5. Drop what you don't use. No settings: `"settings": null` and delete `page/settings.html`. No game picture: remove
   `"capture"` from `needs` and `src/capture.rs`. No program at all (a page only): remove `exe`, `src/` and
   `Cargo.toml`, and the build step from the workflow.
6. Build: `cargo build --release`. To try the program on its own: `cargo run -- --data data` (writes into `.\data`).

## Try it in aLogs (developer mode)

1. Lay out the plug-in's folder at `%LOCALAPPDATA%\aLogs\plugins-dev\<id>\` (the folder named as its id):
   `plugin.json`, `page\`, and `target\release\<id>.exe`.
2. Close aLogs, then start it with `--dev-plugins` (in a shortcut: Target `"...\aLogs\alogs-app.exe" --dev-plugins`).
   That launch loads unsigned plug-ins from `plugins-dev`. A banner says developer mode is on, and **nothing is sent
   to the leaderboards** meanwhile.
3. Your plug-in has its sidebar entry and page; its program runs when `runs` says. Its data folder is
   `%LOCALAPPDATA%\aLogs\plugin-data\<id>\` (`settings.json`, `hosted\`).
4. After a change, copy it there again and restart aLogs with `--dev-plugins`.

To check the zip the way aLogs will: `cargo install --git https://github.com/AniiLogs/aLogs alogs-plugins --bin
plugin-pack`, then `plugin-pack <folder> <id>-<version>.zip`.

## What isn't allowed

A plug-in is refused, or taken off the approved list, if it:

- reads or changes the game's memory or its network traffic (including packet capture or proxies), or changes, moves,
  locks or deletes any of the game's files (reading its installed files is fine);
- runs `"always"` when it only does something while the game is open (choose `runs` honestly, above);
- plays for the player: aiming, moving, fighting, farming or answering for them, or anything that acts without the
  player in front of it;
- captures the screen on its own while aLogs runs (read aLogs' shared capture instead);
- changes what aLogs reads or sends to the leaderboards, or sends anything about other players;
- sends the player's data anywhere they weren't clearly told about (say what, where and why on its page), or takes
  their Discord sign-in or any password;
- hides what it does, downloads and runs code that wasn't approved, or updates itself outside aLogs;
- writes outside its data folder (its install folder is checked against the approved download), or in another
  plug-in's folder.

The full list: [docs/plugin-makers.md, "What isn't allowed"](https://github.com/AniiLogs/aLogs/blob/main/docs/plugin-makers.md#what-isnt-allowed).

## Send it in

1. Say in your README what the plug-in does, what it reads, what it writes, and what it sends anywhere.
2. Raise `version` in `plugin.json`, add its section to `CHANGELOG.md` and merge to main: the workflow publishes release `v<version>` with
   `<id>-<version>.zip`.
3. Open an issue at [AniiLogs/aLogs](https://github.com/AniiLogs/aLogs/issues/new) titled **"Plug-in: &lt;name&gt;"**,
   with the release's link.
4. AniiLogs reads the code and the release. It goes on the signed approved list (usually for your plug-in, not one
   version: below), and players can install it from General Settings › Plug-ins.

**Your repository can be anywhere on GitHub.** It doesn't have to be in the AniiLogs organization: the approved list
takes any `owner/name` repository, so a plug-in from outside works the same way.

**How your updates reach players depends on how it was approved:**

- **With your repository** (the usual way): every release you publish reaches players, usually within 15 minutes, with
  nothing to approve again. Treat each release as going out to everyone.
- **Pinned** (the owner's choice, for example for a plug-in from outside AniiLogs): the list names only the version
  that was approved by hand, so later releases install only after the owner approves each one. Say in your issue when
  a new version is out.

Either way the owner can block a version, or take a plug-in off the list. Never replace a release's asset; publish a
new version instead.

## Licence

The template is MIT, see [LICENSE](LICENSE).
