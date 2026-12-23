# flockbell

把你的 coding agent 放上 MacBook 的瀏海。就像每隻羊都掛著鈴鐺：不用一直盯著羊群，也知道哪一隻要你過去。

flockbell 讀的是 [herdr-core](https://github.com/herdrdev/herdr-core)（`hc`），所以不管 agent 是誰開的都看得到：Herdr、你自己的 app，或直接在終端機打 `hc run`。這是獨立的專案，不是 Herdr 官方做的。

[English](README.md)

## 看得到什麼

**收起來時**，瀏海旁邊寫幾個 agent 在等你、幾個在做事，或你上次看過之後做完了幾個。知道進度時，右邊會有一圈進度。

**打開時**，把滑鼠移到瀏海：

- 等你、執行中、做完了，最急的排前面
- 每個 app 一個分頁，每一列也寫出是哪個 app 的
- 點一列，就回到那個 app 裡的那個 agent
- app 加上的按鈕，例如下一步

**跳出來 6 秒**：agent 開始等你、出錯或做完時。可以有音效，也可以關掉。

## 所有 app 共用一個島

兩個 app 各自在瀏海上畫東西，會互相蓋住。有了 flockbell，app 不用自己畫：在 agent 上貼一個標記，再用一份小文件補上狀態說不出來的內容。作法見 [docs/integrate.zh-TW.md](docs/integrate.zh-TW.md)。

螢幕沒有瀏海時，有事才從螢幕上緣伸出同樣的島。瀏海上已經有別的 app 的島時，flockbell 會先讓開，那一個關掉後再自己回來。

## 安裝

需要 macOS 13 以上、herdr-core、[Rust](https://rustup.rs) 和 Node.js。

```sh
git clone https://github.com/MomoChenisMe/flockbell
cd flockbell
npm install
npm run install:mac
```

目前還沒有簽章好的下載版。

## 設定

按選單列的圖示：要顯示哪些來源、音效，以及登入時要不要打開。

## 不做的事

- 不替你回答 agent，也不替你同意權限。
- 不會啟動 herdr-core。`hc` 停掉時，flockbell 就等著。
- 不把任何資料送出去。只有 flockbell 和你 Mac 上的 `hc` 在說話。

## 開發

```sh
npm run dev     # 執行
npm test        # 測試：列表怎麼排、設定、瀏海是否被佔用
```

## 授權

[MIT](LICENSE)
