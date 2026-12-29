## 0.24.0

### 変更点

- Rust の WASM 8 件と Sixel ヘルパーを npm パッケージへ同梱し、各ローダーが `lib/rust` から読み込むようにしました。
- `/update` を `puyokura/dsh-TUI-rs` の GitHub Release で配布する `dsh-tui-<version>.tgz` に対応させました。
- 日本語 UI の文言を自然な表現へ整えました。
- `dsh-working-activity` のステータス表示を日本語化しました。日本語の辞書・フレーズプール・停止理由・HUD を追加し、日本語で表示します。
- クリップボード補助プロセスのパイプ解放と検証スクリプトの安定化を行いました。

### 新機能

- Rust 成果物のビルドを `pnpm build:rust` で自動化し、`pnpm compile` が `lib/rust` へ同梱します。`verify:package` が同梱物を検査します。
- タグ push 時に `dsh-tui-<version>.tgz` をビルドして GitHub Release へ添付する workflow を追加しました。
- `dsh-working-activity` の日本語表示に対応しました。

### 注意点

- Sixel ヘルパーはビルドしたプラットフォーム向けのみ同梱します。現在の Release は Linux x64 向けで、他のプラットフォームでは TS 実装へフォールバックします。
- 日本語表示では `dsh-working-activity` のラベル・フレーズ・停止理由・HUD・完了表示を日本語で表示します。
- 対応 DSH は `0.4.0-rc.1`、Node は `^24.22.3 || >=26.13.1` です。Claude/Codex/ACP バックエンドは従来どおり利用できます。
- このリポジトリは `ccch1mneyyy/dsh-TUI` のフォークです。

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
