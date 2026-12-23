# flockbell

Your coding agents in the MacBook's notch. A bell on every sheep: you hear which one needs you, without watching the flock.

flockbell reads [herdr-core](https://github.com/herdrdev/herdr-core) (`hc`), so it shows every agent that runs there, whichever app started it: Herdr, your own app, or `hc run` in a terminal. It is an independent project, not made by or affiliated with Herdr.

[繁體中文](README.zh-TW.md)

## What it shows

**Closed**, beside the notch: how many agents need you, how many work, or how many finished since you last looked. A progress, when one is known, is a ring on the right.

**Open**, when the pointer comes to the notch:

- who needs you, who works and who is done, most urgent first
- a tab for each app the agents come from, and the app's name on every row
- a click brings you to the agent, in the app it belongs to
- buttons an app has added, such as the next step

**For six seconds**, when an agent starts to need you, fails or finishes. With a sound, if you like.

## One island for every app

Two apps that each draw on the notch cover each other. With flockbell an app draws nothing there: it puts a label on its agents, and adds what a status cannot say in a small document. See [docs/integrate.md](docs/integrate.md).

On a screen without a notch, the same island comes out of the top edge when there is something to say. While another app has its island on the notch, flockbell stays away, and comes back by itself when that one is gone.

## Install

You need macOS 13 or later, herdr-core, [Rust](https://rustup.rs) and Node.js.

```sh
git clone https://github.com/MomoChenisMe/flockbell
cd flockbell
npm install
npm run install:mac
```

There is no signed download yet.

## Settings

The menu bar icon: which sources to show, sounds, and whether it opens at login.

## What it does not do

- It does not answer an agent for you, and does not agree to permissions.
- It does not start herdr-core. When `hc` is stopped, flockbell waits.
- It sends nothing anywhere. Everything stays between flockbell and `hc` on your Mac.

## Develop

```sh
npm run dev     # run it
npm test        # the model, the settings and the check for other apps on the notch
```

| Part | What it does |
|---|---|
| `src-tauri/src/model.rs` | works out the rows, their source and what is news |
| `src-tauri/src/hc.rs` | the line to herdr-core |
| `src-tauri/src/island.rs` | the window over the notch |
| `src-tauri/src/tray.rs` | the menu bar icon and its menu |
| `ui/` | draws the island |

## License

[MIT](LICENSE)
