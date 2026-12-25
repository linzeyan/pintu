# Pintu

<img src="web/public/icon.svg" width="96" height="96" alt="">

把照片變成著色頁或拼圖：<https://puzzle-coloring.pages.dev>

- 照片拖進頁面、貼上，或選一個檔案。
- **著色頁**：輪廓都是封閉的，每一塊都能上色。細節有簡單、適中、精細，線條粗細可以選。
- **拼圖**：選片數、形狀、立體感和線條顏色，不喜歡就換個切法。
- 下載 PNG 或直接列印。著色頁是 A4 300 dpi，拼圖保留照片原本的大小。

電腦和手機都能用，有中文和英文介面。照片只在你的裝置上處理，不會上傳。

## 開發

需要 [mise](https://mise.jdx.dev)、Rust（rustup）、Node 22 和 pnpm。

```bash
make setup   # 安裝工具和依賴
make run     # 開發伺服器
make check   # push 前要過的檢查
```

其他指令看 `make`。推到 `main` 會跑測試並部署網站。

- `crates/pintu-core`：影像處理，Rust 編譯成 WebAssembly，在 worker 裡執行
- `web`：介面，沒有用框架的 JavaScript
- `docs/spec.md`：規格與做法

## 授權

程式碼採 Apache License 2.0（見 `LICENSE`）。

## 贊助

贊助完全自願，不會解鎖任何功能。除了 Ko-fi，也可以用 [USDT 或 BTC](https://linzeyan.github.io/zh-tw/support/)。

<a href="https://ko-fi.com/C7A32D2NFU"><img height="36" src="https://storage.ko-fi.com/cdn/kofi6.png?v=6" alt="Buy Me a Coffee at ko-fi.com"></a>
