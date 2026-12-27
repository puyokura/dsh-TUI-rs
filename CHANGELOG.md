## 0.23.0

### 変更点

- 画像の Sixel 量子化・エンコード、LaTeX 数式レンダラー、セッション/Codex ロールアウト JSONL 解析、Markdown 前処理・ANSI ラン解析、文字列幅計算・切り詰め・折り返し、BMP/DIB から PNG 変換を Rust / Rust WASM へ移行しました。
- welcome ページでのカーネル自動 probe をやめ、`/kernel` を開いた時または直接切り替える時だけ検出するようにしました。
- 上流 v0.22.1 の変更（セッション検索、補助モデル設定、複数フォルダーのワークスペース、DSH 0.4.0 のチーム・ジョブ・セッションライフサイクル対応）を取り込みました。

### 新機能

- UI 全体を日本語化し、`/lang ja`、`/lang` ピッカー、`/settings` の言語選択、OS locale `ja_*` の自動判定に対応しました。本体・組み込みバックエンド・設定・Tips・ブランド/開屏フォント・ランチャーが対象です。
- ドキュメントと guide を日本語対応に合わせて更新しました。

### 注意点

- Rust バイナリ/WASM はまだ npm パッケージへ同梱していません。有効にするにはリポジトリで `cargo build --release --manifest-path rust/Cargo.toml` と `rust/README.md` の WASM ビルドを実行してください。未ビルド環境では TS 実装へフォールバックします。
- 対応 DSH は `0.4.0-rc.1`、Node は `^24.22.3 || >=26.13.1` です。Claude/Codex/ACP バックエンドは従来どおり利用できます。
- このリポジトリは `ccch1mneyyy/dsh-TUI` のフォークです。既存の `~/.dsh/profiles/dsh-tui` は変更せず、検証には `~/.dsh/profiles/dsh-tui-rust` を使用しています。
