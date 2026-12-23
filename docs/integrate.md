# Put your app on the island

An app that starts its agents with herdr-core is on the island already, as `hc`. Three steps make it its own.

[繁體中文](integrate.zh-TW.md)

## 1. Say which app an agent belongs to

```sh
hc run --bg --label flockbell.source=acme-studio -- claude
```

`flockbell.source` is your app's id: 1 to 22 of `a-z 0-9 - _`. The island gives every source a tab, and the user can hide one. An agent started by a labelled agent belongs to the same source.

Without the label an agent counts as Herdr's if Herdr arranged it, and as `hc` otherwise.

## 2. Say what a click opens

```sh
hc label t7 flockbell.open=acme-studio://agent/t7
```

Any address with `://` works, except `file`, `javascript` and `data`. Without one, a click shows the agent in Herdr.

## 3. Add what a status cannot say

A progress, a better title, a button, or a job that has no terminal. Write one JSON document named `flockbell-<source>` with herdr-core's `doc.set`:

```json
{
  "name": "Acme Studio",
  "color": "#ffd27a",
  "items": [
    {
      "id": "render-12",
      "title": "Episode 12",
      "state": "work",
      "detail": "Rendering",
      "progress": 64,
      "open": "acme-studio://render/12",
      "until_ms": 1797998400000
    },
    {
      "id": "add-invites",
      "terminal": "t7",
      "title": "add-invites",
      "progress": 50,
      "actions": [{ "label": "Archive", "send": "/archive add-invites" }]
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `name`, `color` | how the source is shown; the colour is `#rrggbb` |
| `id` | the same for as long as it is the same thing; required |
| `terminal` | adds to that agent's row instead of making a new one. Its state stays what herdr-core says |
| `state` | `ask`, `work`, `done` or `fail`, for an item without a terminal |
| `title`, `detail` | shown in the row |
| `progress` | 0 to 100 |
| `open` | what a click on the row opens |
| `since_ms` | when it started, in milliseconds since 1970 |
| `until_ms` | not shown after this. Set it a minute ahead and renew it, so a job of an app that crashed does not stay |
| `actions` | at most two buttons. `send` types the text into the agent and presses enter, and shows only when the agent is free. `open` opens an address |

`doc.set` takes the version you last read, so two writers cannot overwrite each other. `hc` has no command for documents; talk to it with `hc connect`, one JSON line per call:

```sh
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"hello","params":{"generation":1}}' \
  '{"jsonrpc":"2.0","id":2,"method":"doc.get","params":{"name":"flockbell-acme-studio"}}' \
  '{"jsonrpc":"2.0","id":3,"method":"doc.set","params":{"name":"flockbell-acme-studio","version":0,"value":{"name":"Acme Studio","items":[]}}}' \
  | hc connect
```

Use the `version` that `doc.get` answered. Set `value` to `null` to take the document away.

Label an agent with your source, or write the document while flockbell runs, before you count on it: herdr-core cannot list documents, so flockbell asks for the ones of sources it has seen.

## What the user has seen

When the user has looked at an agent that is done, flockbell sets `flockbell.seen` on its terminal to the terminal's `turn`. The agent then leaves the list and rests with the idle ones until its next turn; an item without a terminal is not shown again. Read the label to stop showing the agent as new in your app, and set it when the user looks there:

```sh
hc label t7 flockbell.seen=12
```

## See what arrives

```sh
/Applications/flockbell.app/Contents/MacOS/flockbell --print acme-studio
```

prints the rows and sources as JSON.
