# 讓你的 app 出現在島上

用 herdr-core 開 agent 的 app，本來就會出現在島上，名稱是 `hc`。做完下面三步，就會是你自己的。

[English](integrate.md)

## 1. 說明 agent 是哪個 app 的

```sh
hc run --bg --label flockbell.source=acme-studio -- claude
```

`flockbell.source` 是你的 app 的代號，1 到 22 個字，可以用 `a-z 0-9 - _`。每個來源在島上有自己的分頁，使用者也可以隱藏某個來源。由這個 agent 再開出來的 agent，算同一個來源。

沒有這個標記時，Herdr 排版過的 agent 算 Herdr，其他的算 `hc`。

## 2. 說明點下去要開什麼

```sh
hc label t7 flockbell.open=acme-studio://agent/t7
```

有 `://` 的位址都可以，但不能是 `file`、`javascript` 或 `data`。沒有設定時，點下去會在 Herdr 裡顯示那個 agent。

## 3. 補上狀態說不出來的內容

例如進度、更好懂的名稱、按鈕，或沒有終端機的工作。用 herdr-core 的 `doc.set` 寫一份 JSON 文件，名稱是 `flockbell-<代號>`：

```json
{
  "name": "Acme Studio",
  "color": "#ffd27a",
  "items": [
    {
      "id": "render-12",
      "title": "第 12 集",
      "state": "work",
      "detail": "渲染中",
      "progress": 64,
      "open": "acme-studio://render/12",
      "until_ms": 1797998400000
    },
    {
      "id": "add-invites",
      "terminal": "t7",
      "title": "add-invites",
      "progress": 50,
      "actions": [{ "label": "封存", "send": "/archive add-invites" }]
    }
  ]
}
```

| 欄位 | 意思 |
|---|---|
| `name`、`color` | 來源的名稱和顏色，顏色寫成 `#rrggbb` |
| `id` | 必填。同一件事一直用同一個 |
| `terminal` | 補充到那個 agent 的那一列，不另外多一列。狀態仍以 herdr-core 為準 |
| `state` | `ask`（等你）、`work`（執行中）、`done`（做完了）、`fail`（失敗），給沒有終端機的項目用 |
| `title`、`detail` | 那一列的文字 |
| `progress` | 0 到 100 |
| `open` | 點那一列時打開的位址 |
| `since_ms` | 開始的時間，1970 年起的毫秒數 |
| `until_ms` | 過了這個時間就不顯示。設成一分鐘後並持續更新，app 當掉時，舊的進度就不會一直留著 |
| `actions` | 最多兩顆按鈕。`send` 把文字打進那個 agent 再按 Enter，agent 有空時才會出現。`open` 打開位址 |

`doc.set` 要附上你上次讀到的版本，所以兩個程式不會互相蓋掉。`hc` 沒有操作文件的指令，要用 `hc connect`，每行一個 JSON：

```sh
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"hello","params":{"generation":1}}' \
  '{"jsonrpc":"2.0","id":2,"method":"doc.get","params":{"name":"flockbell-acme-studio"}}' \
  '{"jsonrpc":"2.0","id":3,"method":"doc.set","params":{"name":"flockbell-acme-studio","version":0,"value":{"name":"Acme Studio","items":[]}}}' \
  | hc connect
```

`version` 填 `doc.get` 回答的數字。`value` 設成 `null` 就會刪掉這份文件。

正式使用之前，先在 agent 上貼好來源標記，或在 flockbell 開著時寫一次文件。herdr-core 沒辦法列出有哪些文件，flockbell 只會去問它看過的來源。

## 使用者看過了沒

使用者看過做完的 agent 後，flockbell 會在那個終端機貼上 `flockbell.seen`，值是終端機的 `turn`。那個 agent 就離開清單，和閒著的放在一起，直到下一次開工；沒有終端機的項目不再出現。你的 app 可以讀它，不再把那個 agent 當成新的；使用者在你的 app 裡看過時，也由你來貼：

```sh
hc label t7 flockbell.seen=12
```

## 看看收到了什麼

```sh
/Applications/flockbell.app/Contents/MacOS/flockbell --print acme-studio
```

會用 JSON 印出每一列和每個來源。
