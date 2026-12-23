# flockbell

把你的 coding agent 放上 MacBook 的瀏海。就像每隻羊都掛著鈴鐺：不用一直盯著羊群，也知道哪一隻要你過去。

flockbell 讀的是 [herdr-core](https://github.com/herdrdev/herdr-core)（`hc`），所以不管 agent 是誰開的都看得到：Herdr、你自己的 app，或直接在終端機打 `hc run`。這是獨立的專案，不是 Herdr 官方做的。

[English](README.md)

![瀏海上打開的清單：一個 agent 在等你、三個執行中、一個做完了](docs/images/open.zh-TW.png)

## 看得到什麼

**收起來時**，瀏海旁邊寫幾個 agent 在等你、幾個在做事，或你上次看過之後做完了幾個。知道進度時，右邊會有一圈進度。

![收起來時：一個 agent 在等你，一件工作做到 64%](docs/images/closed.zh-TW.png)

**打開時**，把滑鼠移到瀏海：

- 等你、執行中、做完了，最急的排前面
- 做完的看過一次就收掉，要找時點最下面的「閒著的 agent」
- 每個 app 一個分頁，每一列也寫出是哪個 app 的
- 點一列，就回到那個 app 裡的那個 agent
- app 加上的按鈕，例如下一步

**跳出來 6 秒**：agent 開始等你、出錯或做完時。可以有音效，也可以關掉。

![一個 agent 做完了：它那一列，和 app 加上的按鈕](docs/images/toast.zh-TW.png)

圖中都是範例資料。

## 所有 app 共用一個島

兩個 app 各自在瀏海上畫東西，會互相蓋住。有了 flockbell，app 不用自己畫：在 agent 上貼一個標記，再用一份小文件補上狀態說不出來的內容。作法見 [docs/integrate.zh-TW.md](docs/integrate.zh-TW.md)。

螢幕沒有瀏海時，有事才從螢幕上緣伸出同樣的島。瀏海上已經有別的 app 的島時，flockbell 會先讓開，那一個關掉後再自己回來。

## 安裝

需要 macOS 13 以上和 [herdr-core](https://github.com/herdrdev/herdr-core)。

```sh
curl -fsSL https://raw.githubusercontent.com/MomoChenisMe/flockbell/main/install.sh | sh
```

它會下載最新的[版本](https://github.com/MomoChenisMe/flockbell/releases)、核對檢查碼、放進「應用程式」資料夾，然後打開。要更新時，再執行同一行就好。

這個 app 沒有經過 Apple 公證。用瀏覽器下載 zip 會被 macOS 擋下來，用上面那一行不會。

<details>
<summary>自己編譯</summary>

需要 [Rust](https://rustup.rs) 和 Node.js。

```sh
git clone https://github.com/MomoChenisMe/flockbell
cd flockbell
npm install
npm run install:mac
```

</details>

要移除時，從選單列的圖示結束它，再刪掉 `flockbell.app`。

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

### 發新版

把 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 改成同一個版本，再推標籤：

```sh
git tag v0.1.1 && git push origin v0.1.1
```

GitHub Actions 會編譯兩種 Mac 都能用的 app，並建立版本。

## 授權

[MIT](LICENSE)
