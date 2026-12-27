# dsh-tui Rustバックエンド

dsh-tuiの描画層はTypeScript/TSXのReact/Ink実装のまま維持し、CPU負荷の高いバックエンド処理をRustへ置き換える。現在のRust実装はSixel画像の量子化・透明マスク・Sixelエンコードを担当する。最終更新: 2026-12-28。

## 現在の状態

| 項目 | 状態 |
| --- | --- |
| 描画層 | TypeScript/TSXのReact/Ink実装 |
| Rust実装 | Sixel画像のパレット量子化、透明マスク、Sixelエンコード（`rust/`の`dsh-tui-image`） |
| 対象バージョン | dsh-tui `0.22.0`、dsh `0.4.0-rc.1` |
| ビルド | `cargo build --release --manifest-path rust/Cargo.toml` |
| 配布 | Rustバイナリはまだnpmパッケージへ同梱していない。未ビルド環境では従来のsharp＋`sixel`経路へ自動フォールバックする |
| 未コミット変更 | `.gitignore`、`src/ink/sixel-codec.ts`、`rust/` |

## ファイル構成

| パス | 内容 |
| --- | --- |
| `rust/Cargo.toml` | クレート`dsh-tui-image`（外部依存なし） |
| `rust/src/main.rs` | RGBA入力の量子化・透明マスク・Sixelエンコード・バイナリプロトコル |
| `src/ink/sixel-codec.ts` | sharpでリサイズ/合成したRGBAをRustへ渡し、量子化結果をキャッシュして、RustでSixel文字列を生成する。バイナリ未検出・失敗時は従来経路 |

## ビルド

```sh
cargo build --release --manifest-path rust/Cargo.toml
```

生成物は`rust/target/release/dsh-tui-image`。TS側は次の順でバイナリを探索する。

1. 環境変数`DSH_TUI_IMAGE_BIN`のパス
2. カレントディレクトリ配下の`rust/target/release/dsh-tui-image`と`rust/target/debug/dsh-tui-image`
3. モジュールの場所から親ディレクトリへ辿った同じ相対パス

### 環境変数

| 変数 | 使用側 | 用途 |
| --- | --- | --- |
| `DSH_TUI_IMAGE_BIN` | TS | 使用する`dsh-tui-image`バイナリのパスを明示指定 |
| `DSH_TUI_IMAGE_RUST` | TS | `0`を設定するとRust経路を無効化し、従来のsharp＋`sixel`経路を強制する |

## 処理の流れ

1. sharpが元画像をリサイズ・背景合成し、対象サイズのRGBAを返す
2. Rustの`quantize`が透明マスク、パレット量子化、インデックス化を行う
3. TSはパレット・パレットインデックス・アルファビット列を`PreparedSixel`としてキャッシュする
4. Rustの`encode`がキャッシュから指定領域を切り出し、SixelのDCSシーケンスを生成する
5. TSが出力サイズ上限（`SIXEL_MAX_ENCODED_BYTES`）を確認して返す

Rustバイナリが使えない場合は、sharpのパレットPNG量子化と`sixel`パッケージのエンコードを使う従来経路になる。

## プロトコル

### 量子化

```sh
dsh-tui-image quantize --width W --height H [--transparent] [--lineart]
```

- 標準入力: `W * H * 4`バイトのRGBA生データ
- 標準出力: バイナリ形式
  - `DSQ2`（4バイト）
  - width（u32 LE）、height（u32 LE）、palette count（u16 LE）
  - パレットRGB（count × 3バイト）
  - パレットインデックス（幅×高さのu8）
  - アルファビット列（ピクセル数÷8の切り上げバイト。bit=1が不透明）
- `--transparent`: アルファをSixelの2値マスクへ変換する。通常は2×2 Bayerディザ、`--lineart`時は25%しきい値の単純マスク
- `--lineart`が無い場合でも、アルファが0/255のみの画像は従来どおり単純なしきい値と同等の結果になる

### エンコード

```sh
dsh-tui-image encode
```

- 標準入力: `DSQE`で始まるバイナリリクエスト
  - `DSQE`（4バイト）
  - source width、source height、crop left、crop top、crop width、crop height（各u32 LE）
  - palette count（u16 LE）
  - パレットRGB（count × 3バイト）
  - パレットインデックス（source width × source height）
  - アルファビット列（ピクセル数÷8の切り上げバイト）
- 標準出力: SixelのDCSシーケンス（`ESC P0;1;q`で始まり`ESC \`で終わるASCII文字列）
- 出力サイズ上限の判定はTS側で行う

## 量子化・エンコード方式

- 不透明ピクセルのユニーク色が256色以下なら、その色をそのままパレットにして色ずれを避ける
- それ以上なら5ビットRGBヒストグラムを作り、メディアンカットで最大256色のパレットを生成する
- パレットインデックスとアルファビット列をキャッシュし、クロップ時は同じパレットを使う
- Sixel出力は6行単位のバンドごとに色ごとの6ビットパターンを作り、同一パターンの連続を`!<回数><文字>`へランレングス圧縮する
- 透明ピクセルはビットを立てず、その色のデータから除外する

## 計測結果

`node --import tsx/esm scripts/bench-sixel-encode.tsx`の実測値（ミリ秒）。

| サイズ | ケース | Rust経路 | 従来経路 |
| --- | --- | --- | --- |
| 384×192 | flat | 6 | 5 |
| 384×192 | photo | 6 | 15 |
| 384×192 | noise | 22 | 49 |
| 1024×512 | flat | 19 | 22 |
| 1024×512 | photo | 15 | 80 |
| 1024×512 | noise | 66 | 256 |
| 2048×1024 | flat | 61 | 74 |
| 2048×1024 | photo | 42 | 289 |

従来のボトルネックはsharpのパレットPNG量子化と`sixel`パッケージのエンコードだった。量子化に加えてSixelエンコードもRustへ移した結果、1024×512のnoiseで256msから66ms、2048×1024のphotoで289msから42msへ短縮している。

## 検証

次のコマンドで確認した。

- `cargo build --release --manifest-path rust/Cargo.toml`
- `pnpm compile`
- `pnpm run verify:boundary`
- `pnpm run verify:package`
- `pnpm run verify:terminal-images-sixel`
- `pnpm run verify:sixel-transcript`
- `pnpm run verify:terminal-images`
- `pnpm run verify:image-downsample`
- `pnpm run verify:composer-image-tokens`
- `pnpm run verify:transcript-images`
- `pnpm run verify:image-text-fallback`
- `pnpm run verify:math-block-image`
- `pnpm run verify:math-inline-image`
- `DSH_TUI_IMAGE_RUST=0 pnpm run verify:terminal-images-sixel`（従来経路の確認）

`pnpm run verify:image-preview`は全チェック通過の出力後にプロセスが終了しない挙動がこの環境で再現する。Rust経路と`DSH_TUI_IMAGE_RUST=0`のどちらでも同じ挙動だったため、既存の終了ハングと判断している。

## 検証用プロファイル

既存の`~/.dsh/profiles/dsh-tui`は変更せず、検証専用の新規プロファイル`~/.dsh/profiles/dsh-tui-rust`を使用する。

| 項目 | 内容 |
| --- | --- |
| プロファイル | `$DSH_HOME/profiles/dsh-tui-rust` |
| 設定 | `dsh-tui`の`cordis.patch.yml`、`cordis.yml`、`web-search-duckduckgo.mjs`、`pnpm-workspace.yaml`、`compatibility.json`をコピー |
| 認証情報 | 同じ`$DSH_HOME/.credentials.yaml`を共有 |
| パッケージ | リポジトリのローカルビルドを`dsh-tui-0.22.0-local.tgz`としてプロファイル内へ同梱 |
| 起動 | `dsh --profile dsh-tui-rust` |
| 確認 | 元のプロバイダー設定（`open-design`など）が読み込まれ、元のランディング画面で起動し、認証拒否なしで操作できた |

検証では元の`dsh-tui`プロファイルを変更せず、既存の共有設定も書き換えない。Rustパッケージを更新する場合は、リポジトリを再パックして新しい検証用プロファイルへ入れ直す。

## Rust化候補

描画層はTSXのまま維持し、CPU負荷が高く描画層から切り離せる処理を優先する。

| 優先 | 対象 | 理由 | 実装・検証の難しさ |
| --- | --- | --- | --- |
| 1 | 数式レンダラー（`src/terminal-utils/latex.ts`、`math.ts`） | 入力から独立した純粋なCPU処理で、数式を含む会話では毎フレーム実行される。既存のLaTeX検証で仕様を固定できる | 中。N-APIまたは常駐ワーカーで呼ぶ |
| 2 | セッション・トランスクリプト解析（`src/dsh-adapter/sessions/frames.ts`、`digest.ts`、`compat/sessionLog.ts`、`src/backends/claude/transcript-file.ts`、`src/backends/codex/rollout-preview.ts`） | zstdフレーム走査、大量JSONLの読み込み・パース、タイトル抽出が`/resume`や履歴復元の待ち時間になる。Rustなら必要な行だけを解析してJSオブジェクト生成を減らせる | 中。既存の検証スクリプトでパリティを確認する |
| 3 | Markdown解析・シンタックスハイライト（`src/terminal-utils/markdown.ts`、`syntaxRuns.ts`、`cliHighlight.ts`） | 長文やストリーミング更新で`marked`と`highlight.js`の解析が繰り返される | 高。TSX側のトークン表現とテーマ色の対応を維持する必要がある |
| 4 | セッションイベント投影（`src/channel/projection.ts`） | 全イベントをUI行へ畳み込む中核処理で、長時間セッションでは影響が大きい | 高。ドメイン仕様が複雑で回帰リスクが高いため後回し |
| 5 | テキスト幅計算・折返し（`src/ink/stringWidth.ts`、`wrap-text.ts`） | 描画中に高頻度で呼ばれる | 中〜高。1回の処理が小さく、N-API呼び出しのオーバーヘッドで利得が消える可能性がある。バッチ化できる場合のみ有効 |
| 6 | 残りの画像処理（`src/utils/bmp.ts`など） | 既存のsharp/libvipsで大部分がネイティブ実行されるため、追加のRust化利得は小さい | 低 |

## 残件

- `dsh-tui-image`はまだnpmパッケージへ同梱していない。現在はリポジトリ上でビルドした場合のみ有効で、未ビルド環境では従来経路になる。配布する場合はプラットフォーム別バイナリの同梱、読み込み経路、ライセンス・ビルド検証が必要
- ビルド・計測を手動コマンドではなく`package.json`スクリプトなどで自動化する
- `dsh-rules@0.1.7`はdsh `0.4.0-rc.1`非対応としてスキップされる警告が残る（既存環境側の互換性問題）
