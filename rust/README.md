# dsh-tui Rustバックエンド

dsh-tuiの描画層はTypeScript/TSXのReact/Ink実装のまま維持し、CPU負荷の高いバックエンド処理をRustへ置き換える。現在のRust実装はSixel画像の量子化・透明マスク・Sixelエンコード、LaTeX数式レンダラー、セッション・CodexロールアウトのJSONL解析・パック済み行の検証と展開・イベントフィルタ、Markdown前処理とANSIラン解析、ANSIトークナイズ・グラフェム分割・スタイル差分・ANSI文字列スライス・ANSI付き折返し・ANSIテキスト解析・termioパーサーの意味アクション生成、端末入力トークナイズ・キーシーケンス解析、表示幅計算と切り詰め、テキスト差分計算、Yogaフレックスボックスレイアウト、BMP/DIBからPNGへの変換を担当する。最終更新: 2026-12-29。

## 現在の状態

| 項目 | 状態 |
| --- | --- |
| 描画層 | TypeScript/TSXのReact/Ink実装 |
| Rust実装 | Sixel画像のパレット量子化・透明マスク・Sixelエンコード（`dsh-tui-image`）、LaTeX数式レンダラー（`dsh-tui-math`）、セッションdigest・Codexロールアウト解析・パック済み行展開・イベントフィルタ（`dsh-tui-session`）、Markdown前処理・ANSIラン解析（`dsh-tui-markdown`）、ANSIトークナイズ・グラフェム分割・スタイル差分・ANSIスライス・ANSI付き折返し・ANSIテキスト解析・termioパーサーの意味アクション生成・端末入力トークナイズ・キーシーケンス解析（`dsh-tui-ansi`）、表示幅計算・切り詰め（`dsh-tui-width`、共通処理は`dsh-tui-text`）、テキスト差分計算（`dsh-tui-diff`）、Yogaフレックスボックスレイアウト（`dsh-tui-yoga`）、BMP/DIB→PNG変換（`dsh-tui-bmp`） |
| 対象バージョン | dsh-tui `0.24.0`、dsh `0.4.0-rc.1` |
| ビルド | `pnpm build:rust`でWASMとSixelヘルパーをビルドし、`pnpm compile`が`lib/rust`へ同梱する |
| 配布 | npmパッケージにWASM 8件とホスト向けSixelヘルパー`lib/rust/bin/dsh-tui-image-<platform>-<arch>`を同梱する |
| フォールバック | 成果物がない環境や`DSH_TUI_*_RUST=0`ではTS実装・従来のsharp＋`sixel`経路を使う |

## ファイル構成

| パス | 内容 |
| --- | --- |
| `rust/Cargo.toml` | ワークスペース（`dsh-tui-image`、`crates/dsh-tui-math`、`crates/dsh-tui-session`、`crates/dsh-tui-markdown`、`crates/dsh-tui-text`、`crates/dsh-tui-ansi`、`crates/dsh-tui-width`、`crates/dsh-tui-diff`、`crates/dsh-tui-yoga`、`crates/dsh-tui-bmp`、`vendor/yoga-layout-rs`） |
| `rust/src/main.rs` | RGBA入力の量子化・透明マスク・Sixelエンコード・バイナリプロトコル |
| `rust/crates/dsh-tui-math/` | LaTeXパーサー・レイアウト・WebAssemblyエクスポート |
| `rust/crates/dsh-tui-session/` | セッションログの1フレーム分のJSONL解析、digest用事実抽出、Codexロールアウトのturn/item投影、パック済み行の検証・展開、イベントフィルタと継承prefix skip |
| `rust/crates/dsh-tui-markdown/` | プロンプトXMLタグ除去、ANSI SGRラン解析、ハイライト結果の行分割 |
| `rust/crates/dsh-tui-text/` | 文字幅計算・グラフェム分割・切り詰めの共通Rustライブラリ |
| `rust/crates/dsh-tui-ansi/` | ANSIシーケンスのトークナイズ、スタイル縮約、グラフェム分割、ANSIスタイル差分、ANSIスライス、ANSI付き折返し、ANSIテキストのスタイル・リンク解析、termioパーサーの意味アクション生成、端末入力のストリーミングトークナイズ、キーシーケンス解析 |
| `rust/crates/dsh-tui-width/` | UTF-16入力の簡易幅計算、全文字列の幅計算と切り詰めのWebAssemblyエクスポート |
| `rust/crates/dsh-tui-diff/` | jsdiff互換の行・単語差分、構造化パッチ生成、unified diffパース |
| `rust/crates/dsh-tui-yoga/` | Yogaノードツリー・スタイル・measureコールバック・レイアウト結果のWebAssemblyエクスポート |
| `rust/vendor/yoga-layout-rs/` | Yoga 3.2.1互換の純Rustレイアウト実装。TS版と同じ倍精度で計算するよう`f64`化し、`FitContent`のflex解決と列主軸のbasis計測をTS版に合わせて調整。`measured()`と`is_measured()`を公開 |
| `rust/crates/dsh-tui-bmp/` | BMP/DIBの検証、画素のRGB/RGBA変換、PNGエンコード |
| `src/ink/sixel-codec.ts` | sharpでリサイズ/合成したRGBAをRustへ渡し、量子化結果をキャッシュして、RustでSixel文字列を生成する。バイナリ未検出・失敗時は従来経路 |
| `src/terminal-utils/latex-rust.ts` | WASMの読み込みと同期呼び出し |
| `src/terminal-utils/latex.ts` | Rust/WASMが利用可能ならRust実装を呼び、なければTS実装へフォールバック |
| `src/dsh-adapter/sessions/digest-rust.ts` | セッションWASMの読み込みとフレーム解析・プレビュー抽出・イベントフィルタの呼び出し |
| `src/backends/codex/rollout-rust.ts` | CodexロールアウトWASMの読み込みとturns取得 |
| `src/terminal-utils/markdown-rust.ts` | MarkdownWASMの読み込みとXMLタグ除去・ANSIラン解析の呼び出し |
| `src/ink/ansi-rust.ts` | ANSI WASMの読み込みと行クラスタリング・スタイル差分・ANSIスライス・折返し・ANSIテキスト解析・termioパーサーの呼び出し |
| `src/ink/Ansi.tsx` | Rust/WASMが利用可能ならRustのANSIテキスト解析を使い、なければtermio Parser（Rust/WASMまたはTS）へフォールバック |
| `src/ink/termio/tokenize.ts` | Rust/WASMが利用可能ならRustの入力トークナイザを呼び、なければTS実装へフォールバック |
| `src/ink/termio/parser.ts` | トークン列とパーサー状態をRust/WASMの意味アクション生成へ渡し、失敗時はTS実装へフォールバック |
| `src/ink/parse-keypress.ts` | ESCを含むキーシーケンスをRustのキー解析へ委譲し、単一文字入力はTSの高速経路を使う |
| `src/ink/stringWidth-rust.ts` | 幅計算WASMの読み込みと幅・切り詰め呼び出し |
| `src/utils/sliceAnsi.ts` | Rust/WASMが利用可能ならRust実装を呼び、なければTS実装へフォールバック |
| `src/utils/diff-rust.ts` | 差分WASMの読み込みと`diffLines`/`diffWords`/`structuredPatch`/`parsePatch`のフォールバック |
| `src/native-ts/yoga-layout/wasm.ts` | Yoga WASMの読み込み、`Node`互換API、JS measureコールバックとの橋渡し、TS版へのフォールバック |
| `src/ink/layout/yoga.ts` | `YogaLayoutNode`をRust/WASMの`WasmNode`へ接続する |
| `src/utils/bmp.ts` | WASMが利用可能ならRustでBMP/DIBをPNGへ変換し、なければTS実装へフォールバックする |

## ビルド

```sh
# 8件のWASMとSixelヘルパーをまとめてビルド
pnpm build:rust

# コンパイルしてlib/rustへ同梱
pnpm compile

# Sixel画像バックエンド
cargo build --release --manifest-path rust/Cargo.toml

# LaTeX数式レンダラー（WebAssembly）
cargo build --release --target wasm32-unknown-unknown -p dsh-tui-math --manifest-path rust/Cargo.toml

# セッション・Codexロールアウト解析（WebAssembly）
cargo build --release --target wasm32-unknown-unknown -p dsh-tui-session --manifest-path rust/Cargo.toml

# Markdown前処理・ANSIラン解析（WebAssembly）
cargo build --release --target wasm32-unknown-unknown -p dsh-tui-markdown --manifest-path rust/Cargo.toml

# ANSIトークナイズ・グラフェム分割・スタイル差分・termioパーサー（WebAssembly）
cargo build --release --target wasm32-unknown-unknown -p dsh-tui-ansi --manifest-path rust/Cargo.toml

# テキスト差分計算（WebAssembly）
cargo build --release --target wasm32-unknown-unknown -p dsh-tui-diff --manifest-path rust/Cargo.toml

# Yogaレイアウト（WebAssembly）
cargo build --release --target wasm32-unknown-unknown -p dsh-tui-yoga --manifest-path rust/Cargo.toml

# 文字表示幅計算（WebAssembly）
cargo build --release --target wasm32-unknown-unknown -p dsh-tui-width --manifest-path rust/Cargo.toml

# BMP/DIB→PNG変換（WebAssembly）
cargo build --release --target wasm32-unknown-unknown -p dsh-tui-bmp --manifest-path rust/Cargo.toml
```

Sixelの生成物は`rust/target/release/dsh-tui-image`、LaTeXの生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_math.wasm`、セッション解析の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_session.wasm`、Markdown補助の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_markdown.wasm`、ANSI解析の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_ansi.wasm`、差分計算の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_diff.wasm`、Yogaレイアウトの生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_yoga.wasm`、幅計算の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_width.wasm`、BMP変換の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_bmp.wasm`。

`pnpm compile`は成果物が無ければ`scripts/build-rust.mjs --if-needed`を実行し、`lib/rust/wasm/`へ8件のWASMを、`lib/rust/bin/dsh-tui-image-<platform>-<arch>`へホスト向けSixelヘルパーをコピーする。Rustツールチェーンや`wasm32-unknown-unknown`ターゲットが無い環境ではコピーを省略し、TSフォールバックで動作する。`verify:package`は8件のWASMと現在のプラットフォーム向けSixelヘルパーがtarballに含まれることを検査する。

TS側は次の順でSixelバイナリを探索する。

1. 環境変数`DSH_TUI_IMAGE_BIN`のパス
2. カレントディレクトリ配下の`rust/target/release/dsh-tui-image`と`rust/target/debug/dsh-tui-image`
3. モジュールの場所から親ディレクトリへ辿った`rust/target/...`と`rust/bin/dsh-tui-image-<platform>-<arch>`

WASMローダーも環境変数、カレントディレクトリの`rust/target/...`、モジュールの親ディレクトリの`rust/target/...`と`rust/wasm/`を順に探索する。インストール済みパッケージでは`lib/rust/wasm/`と`lib/rust/bin/`が見つかる。

### 環境変数

| 変数 | 使用側 | 用途 |
| --- | --- | --- |
| `DSH_TUI_IMAGE_BIN` | TS | 使用する`dsh-tui-image`バイナリのパスを明示指定 |
| `DSH_TUI_IMAGE_RUST` | TS | `0`を設定するとRust経路を無効化し、従来のsharp＋`sixel`経路を強制する |
| `DSH_TUI_MATH_WASM` | TS | 使用する`dsh_tui_math.wasm`のパスを明示指定 |
| `DSH_TUI_MATH_RUST` | TS | `0`を設定するとWASM経路を無効化し、TS実装を強制する |
| `DSH_TUI_SESSION_WASM` | TS | 使用する`dsh_tui_session.wasm`のパスを明示指定 |
| `DSH_TUI_SESSION_RUST` | TS | `0`を設定するとWASM経路を無効化し、TS実装を強制する |
| `DSH_TUI_MARKDOWN_WASM` | TS | 使用する`dsh_tui_markdown.wasm`のパスを明示指定 |
| `DSH_TUI_MARKDOWN_RUST` | TS | `0`を設定するとWASM経路を無効化し、TS実装を強制する |
| `DSH_TUI_ANSI_WASM` | TS | 使用する`dsh_tui_ansi.wasm`のパスを明示指定 |
| `DSH_TUI_ANSI_RUST` | TS | `0`を設定するとWASM経路を無効化し、TS実装を強制する |
| `DSH_TUI_DIFF_WASM` | TS | 使用する`dsh_tui_diff.wasm`のパスを明示指定 |
| `DSH_TUI_DIFF_RUST` | TS | `0`を設定するとWASM経路を無効化し、jsdiff実装を強制する |
| `DSH_TUI_YOGA_WASM` | TS | 使用する`dsh_tui_yoga.wasm`のパスを明示指定 |
| `DSH_TUI_YOGA_RUST` | TS | `0`を設定するとWASM経路を無効化し、TS版Yoga実装を強制する |
| `DSH_TUI_WIDTH_WASM` | TS | 使用する`dsh_tui_width.wasm`のパスを明示指定 |
| `DSH_TUI_WIDTH_RUST` | TS | `0`を設定するとWASM経路を無効化し、TS実装を強制する |
| `DSH_TUI_BMP_WASM` | TS | 使用する`dsh_tui_bmp.wasm`のパスを明示指定 |
| `DSH_TUI_BMP_RUST` | TS | `0`を設定するとWASM経路を無効化し、TS実装を強制する |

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

## LaTeX数式レンダラー

`rust/crates/dsh-tui-math`は`src/terminal-utils/latex.ts`のTeXサブセット（記号、スクリプト、分数、根号、アクセント、演算子の上下限、行列、cases、aligned）をRustへ移植したもの。WebAssemblyとしてビルドし、TSから同期呼び出しする。

- 入出力: UTF-8文字列。`display`フラグで表示用の縦積みレイアウトを切り替える
- ABI: `alloc`、`dealloc`、`render_latex(ptr, len, display)`、`result_ptr`
- 未対応・不正な式では`-1`を返し、TS側では`undefined`として扱う
- 探索順: 環境変数`DSH_TUI_MATH_WASM`、カレントディレクトリ配下の`rust/target/wasm32-unknown-unknown/release/dsh_tui_math.wasm`、モジュールの親ディレクトリ
- WASMが見つからない場合や`DSH_TUI_MATH_RUST=0`の場合はTS実装を使う
- 記号・コマンド表は`src/terminal-utils/latex.ts`から生成した`rust/crates/dsh-tui-math/src/tables.rs`に保持する。TS側の表を更新した場合は同期する

## セッション・Codexロールアウト解析

`rust/crates/dsh-tui-session`はWebAssemblyとしてビルドし、Node側のZstandard展開とファイルI/Oはそのままに、zstdフレーム境界の構造走査、JSONLの解析、必要な事実の抽出を担当する。

- フレーム走査: 圧縮データを展開せずにRFC 8878のフレームヘッダーとブロック列をたどり、`walkFrames`と`resyncFrames`の結果を返す
- セッションdigest: 1フレーム分のJSONLから、人間のプロンプト、タイトルと出所、モデル、サブエージェントラベル、末尾タイトル・モデル、プレビュー項目を抽出する
- セッション復旧: 逆順スキャンのフレームから最新タイトル・モデル・先頭行種別を返し、先頭プロンプト復旧では人間プロンプトの有無と本文を返す
- 追加差分: 追記されたフレーム群から最新タイトル・モデル・ラベルと人間プロンプトの有無を集約する
- Codexロールアウト: 全JSONLを解析し、セッションメタデータと非対応履歴を検証した上で、legacy/paginatedのturnとitemを投影する。Node側は結果のturnを既存の`replayTurns`へ渡す
- パック済み行: 旧形式の`text-chunks`、`reasoning-chunks`、`tool-call-chunks`を厳密に検証し、`assistant/chunk`イベント列へ展開する。`storage_record_member_count`は展開前のバジェット判定用メンバー数を返す
- イベントフィルタ: 展開後のイベント列について、`seq`の数値性、`ignorable`、`skipBelowSeq`による継承prefix skip（`session/title`は例外）、`maxEvents`と`maxScanned`の予算をRustで判定し、収集対象のインデックスと走査数を返す。TS側は非パック行を最大1024件まとめて渡し、予算に余裕がある間はパック行も同じバッチに含める
- ABI: `alloc`、`dealloc`、`walk_frames`、`resync_frames`、`analyze_head`、`analyze_tail`、`analyze_suffix`、`analyze_latest`、`analyze_first_prompt`、`preview_entries`、`codex_preview`、`decode_storage_record`、`storage_record_member_count`、`filter_events`、`result_ptr`
- フレームの展開やJSONLの不正行は、従来の`decodeFrame`と同じくフレーム単位で失敗として扱う
- 探索順: 環境変数`DSH_TUI_SESSION_WASM`、カレントディレクトリ配下の`rust/target/wasm32-unknown-unknown/release/dsh_tui_session.wasm`、モジュールの親ディレクトリ
- WASMが見つからない場合や`DSH_TUI_SESSION_RUST=0`の場合はTS実装を使う

## Markdown前処理・ANSIラン解析

`rust/crates/dsh-tui-markdown`は、Markdownレンダリングの前後で走る文字列処理をWebAssemblyで担当する。

- プロンプトXMLタグ除去: `stripPromptXMLTags`と同じ規則で`<commit_analysis>`、`<context>`、`<function_analysis>`、`<pr_analysis>`ブロックを削除し、JSと同じ空白規則で前後をトリムする
- ANSI SGRラン解析: ハイライト結果の`\x1b[...m`を解析し、テキストと色（`rgb(...)`、`ansi256(...)`、ANSI16）のランへ変換する
- 行分割: ハイライト結果を色を保持したまま行ごとのランへ分割する
- ABI: `alloc`、`dealloc`、`strip_prompt_xml_tags`、`parse_ansi_runs`、`parse_ansi_lines`、`result_ptr`
- 入力に孤立サロゲートが含まれる場合はTS実装へフォールバックする
- Markdownの字句解析（marked）とシンタックスハイライト本体（cli-highlight/highlight.js）はTSのまま維持する
- 探索順: 環境変数`DSH_TUI_MARKDOWN_WASM`、カレントディレクトリ配下の`rust/target/wasm32-unknown-unknown/release/dsh_tui_markdown.wasm`、モジュールの親ディレクトリ
- WASMが見つからない場合や`DSH_TUI_MARKDOWN_RUST=0`の場合はTS実装を使う

## ANSIトークナイズ・グラフェム分割・スタイル差分・termioパーサー

`rust/crates/dsh-tui-ansi`は、描画フレームごとに走るANSI付き行の解析をWebAssemblyで担当する。

- トークナイズ: `@alcalzone/ansi-tokenize`と同じ規則でSGR、OSC 8ハイパーリンク、その他のOSC制御シーケンス、表示文字をトークン化する
- スタイル縮約: リセット、終了コード、上書き関係、太字と淡色の共存をTS実装と同じ規則で処理する
- グラフェム分割: スタイルごとにまとめた表示文字列をUnicode拡張書記素クラスタへ分割する
- 行クラスタリング: `src/ink/output.ts`へ「スタイルスタック + グラフェム列」のランを返し、スタイルIDの登録とハイパーリンク抽出はTS側で行う
- スタイル差分: `src/ink/screen.ts`の`transitionAnsiCodes`用に、2つのスタイルスタック間の最小ANSIコード列を返す
- ANSIスライス: `src/utils/sliceAnsi.ts`の表示セル単位の切り出しを、トークン化・幅計算・スタイル復元までRustで行う
- ANSI付き折返し: `src/ink/wrapAnsi.ts`の`wrapAnsi`を、タブ展開、単語分割、CJK改行、ハード改行、スタイル・ハイパーリンクの行またぎ復元までRustで行う。ストリーミング用の増分スロットはTS側に残す
- ANSIテキスト解析: `src/ink/Ansi.tsx`向けに、SGRのスタイル適用、OSC 8リンク、BEL除去、その他の制御シーケンスの無視をRustで行い、「テキスト + TextStyle + URL」のランを返す
- termioパーサー: `src/ink/termio/parser.ts`の全アクション（テキスト・BEL、SGRスタイル更新、CSIのカーソル・消去・スクロール・モード・DECSCUSR、OSCのタイトル・ハイパーリンク・タブステータス、ESC、未知シーケンス）を、TSトークナイザが返すトークン列とパーサー状態からRustで生成し、更新後のstyle・inLink・linkUrlを返す。TSの`Parser`は同じトークナイザを維持し、WASMが使えない場合や数値として表現できないパラメータ・孤立サロゲートを含む場合はTS実装へフォールバックする
- 端末入力トークナイズ: `src/ink/termio/tokenize.ts`の状態機械（ground/escape/CSI/SS3/OSC/DCS/APC、X10マウス、C0分割）をUTF-16コード単位のままRustで処理し、未完了シーケンスのバッファを呼び出し間で保持する。WASM呼び出しのオーバーヘッドが支配的な短い入力や制御文字を含む入力はTS実装を使い、1024コード単位以上の印字可能テキストだけRust経路を使う
- キーシーケンス解析: `src/ink/parse-keypress.ts`のESC系入力をRustで解析し、Kitty CSI u、modifyOtherKeys、SGR/X10マウスホイール、ナビゲーション・ファンクションキー、修飾キー、イベント種別をParsedKeyとして返す。`parseMultipleKeypresses`の状態管理と単一文字の高速経路はTSに残す
- ABI: `alloc`、`dealloc`、`cluster_ansi_line`、`diff_ansi_codes`、`slice_ansi`、`wrap_ansi`、`parse_ansi_text`、`parse_ansi_tokens`、`tokenize_input`、`parse_keypress`、`result_ptr`
- 探索順: 環境変数`DSH_TUI_ANSI_WASM`、カレントディレクトリ配下の`rust/target/wasm32-unknown-unknown/release/dsh_tui_ansi.wasm`、モジュールの親ディレクトリ
- WASMが見つからない場合や`DSH_TUI_ANSI_RUST=0`の場合はTS実装を使う。`wrapAnsi`は孤立サロゲート、U+094Dを含む文字列、不正な列数でもnpm `wrap-ansi`へフォールバックする

## 表示幅計算

`rust/crates/dsh-tui-width`は、表示幅計算と切り詰めをWebAssemblyで提供する。共通の幅ルールは`dsh-tui-text`に置き、`dsh-tui-ansi`と共有する。

- 幅ルール: `get-east-asian-width`のwide/fullwidth範囲、`stringWidth.ts`のゼロ幅判定、絵文字の表示幅規則を同じ結果になるように適用する
- 簡易経路: UTF-16コード単位の入力を受け取り、結合が必要な文字を含まない文字列を高速に計算する。孤立サロゲートもJSと同じ幅0として扱う
- 全文字経路: 拡張グラフェムクラスタ、絵文字、地域指示子、異体字セレクタ、ZWJを含む文字列の幅と切り詰めを計算する
- `stringWidth.ts`は結合対象を含む文字列でRustの全文字経路を使う。孤立サロゲートと、非インド文字の基底に結合するU+094Dを含む文字列はIntl.Segmenter経路へフォールバックする
- `truncateToWidth`は32コード単位以上でRustを使い、簡易経路が使えない場合は全文字経路を使う
- `wrapText`のtruncate系モードは、ASCII印字可能文字・かな・CJK漢字・ハングル音節・全角英数記号だけで構成される場合に限り、Rustで切り詰め結果を生成する。それ以外はTS実装へフォールバックする
- ABI: `alloc`、`dealloc`、`string_width_simple`、`truncate_to_width_simple`、`truncate_plain`、`code_point_simple_width`、`string_width_full`、`truncate_to_width_full`、`result_ptr`
- 探索順: 環境変数`DSH_TUI_WIDTH_WASM`、カレントディレクトリ配下の`rust/target/wasm32-unknown-unknown/release/dsh_tui_width.wasm`、モジュールの親ディレクトリ
- WASMが見つからない場合や`DSH_TUI_WIDTH_RUST=0`の場合はTS実装を使う

## テキスト差分計算

`rust/crates/dsh-tui-diff`は、ツールカードの差分表示で使うjsdiff互換の処理をWebAssemblyで担当する。

- 差分アルゴリズム: jsdiffと同じMyers差分（`maxEditLength`と`timeout`による中断を含む）
- 行差分: `diffLines`互換。改行を保持した行トークンへ分割して比較する
- 単語差分: `diffWords`互換。英数字・ラテン拡張文字の語、空白、記号をトークン化し、変更前後の空白重複を整理する
- パッチ生成: `structuredPatch`互換。コンテキスト行数、ハンクの行番号、`\ No newline at end of file`を扱う
- パッチ解析: `parsePatch`互換。ファイルヘッダ、ハンク、コンテキスト・追加・削除行を検証する
- 統合先: `src/components/SplitDiffView.tsx`、`src/components/approvalDiffLines.ts`、`src/components/diffPatch.ts`、`src/components/messages/AssistantToolUseMessage.tsx`
- ABI: `alloc`、`dealloc`、`diff_lines`、`diff_words`、`structured_patch`、`parse_patch`、`result_ptr`
- 探索順: 環境変数`DSH_TUI_DIFF_WASM`、カレントディレクトリ配下の`rust/target/wasm32-unknown-unknown/release/dsh_tui_diff.wasm`、モジュールの親ディレクトリ
- WASMが見つからない場合や`DSH_TUI_DIFF_RUST=0`の場合は`diff`パッケージへフォールバックする

## Yogaレイアウト

`rust/crates/dsh-tui-yoga`は、Inkのレイアウトに使うYoga互換のフレックスボックス計算をWebAssemblyで担当する。レイアウト本体は`rust/vendor/yoga-layout-rs`のYoga 3.2.1互換実装を使い、TS版Yogaと同じ倍精度（`f64`）で計算する。`FitContent`コンテナのflex解決、計測パスのflexスキップ条件、列コンテナの主軸basis計測はTS版と同じ結果になるよう調整している。

- ノード管理: 生成・破棄・子の挿入と削除・dirty追跡・スタイルのコピーをWebAssembly側のツリーで管理する
- スタイル: flex-direction、flex-grow/shrink/basis、align-items/self/content、justify-content、margin・padding・border・gap、width・height・min・max、position、display、overflow、wrap、direction、aspect-ratioを扱う
- measure: テキストなどの葉ノードはWASM import `env.js_measure(node, width, widthMode, height, heightMode, outPtr)`でJSのmeasure関数を呼び、結果を`f64`で受け取る
- レイアウト結果: ルート配下の各ノードについて、left・top・width・height・measure幅・border・padding・marginをJSONで返し、TS側の`WasmNode.layout`へ反映する
- ABI: `alloc`、`dealloc`、`node_create`、`node_free_recursive`、`node_insert_child`、`node_remove_child`、`node_mark_dirty`、`node_is_dirty`、`node_set_measured`、`node_set_reference_baseline`、`node_set_always_forms_containing_block`、`node_set_style_enum`、`node_set_dimension`、`node_set_flex_basis`、`node_set_flex_grow`、`node_set_flex_shrink`、`node_set_flex`、`node_set_edge_length`、`node_set_border`、`node_set_gap`、`node_set_aspect_ratio`、`node_copy_style`、`node_calculate_layout`、`get_counters`、`result_ptr`
- 統合先: `src/native-ts/yoga-layout/wasm.ts`と`src/ink/layout/yoga.ts`。`getYogaCounters`もWASM側の計測値を返す
- 探索順: 環境変数`DSH_TUI_YOGA_WASM`、カレントディレクトリ配下の`rust/target/wasm32-unknown-unknown/release/dsh_tui_yoga.wasm`、モジュールの親ディレクトリ
- WASMが見つからない場合や`DSH_TUI_YOGA_RUST=0`の場合は`src/native-ts/yoga-layout/index.ts`のTS実装へフォールバックする
- 計測: `scripts/bench-yoga.tsx`のsteadyで平均2.05ms（TS版2.98ms）、stormで平均1.62ms（TS版5.99ms）、finalで平均1.11ms（TS版3.61ms）

## BMP/DIB→PNG変換

`rust/crates/dsh-tui-bmp`は、クリップボードのBMPファイルとヘッダーなしDIBをPNGへ変換する。

- 対象: 非圧縮24/32ビットのBI_RGB、BI_BITFIELDS、BI_ALPHABITFIELDS。上下どちらの向きにも対応する
- 検証: DIBヘッダーサイズ、幅・高さ、画素数上限（1億画素）、ビット深度、圧縮方式、チャネルマスク、カラーテーブル、オフセット、画素データ長をTS実装と同じ規則で検証する
- 画素変換: マスクからRGBを抽出してスケールし、32ビットでアルファマスクが実際に使われている場合だけRGBAとして出力する。下向きBMPは行順を反転する
- PNG: フィルター0の行データを生成し、`flate2`でzlib圧縮、`crc32fast`でチャンクCRCを付与してPNGを組み立てる
- ABI: `alloc`、`dealloc`、`looks_like_bitmap`、`bmp_to_png`、`result_ptr`
- 探索順: 環境変数`DSH_TUI_BMP_WASM`、カレントディレクトリ配下の`rust/target/wasm32-unknown-unknown/release/dsh_tui_bmp.wasm`、モジュールの親ディレクトリ
- WASMが見つからない場合や`DSH_TUI_BMP_RUST=0`の場合はTS実装を使う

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
- `pnpm run verify:build`
- `pnpm run verify:bun-package`
- `pnpm run verify:boundary`
- `pnpm run verify:package`
- `pnpm run verify:latex-math`（Rust/WASM経路と`DSH_TUI_MATH_RUST=0`のTS経路）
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
- `node scripts/verify-packed-row-budget.mjs`（Rust経路と`DSH_TUI_SESSION_RUST=0`）
- `node --import tsx/esm scripts/verify-session-tree.tsx`（Rust経路と`DSH_TUI_SESSION_RUST=0`）
- 55通りの予算・prefix skip・パック行・破損行ケースで、セッションログ読取のRustとTSの出力差分0
- `node --import tsx/esm scripts/verify-session-model-recovery.ts`
- `node --import tsx/esm scripts/verify-session-emptiness.ts`
- `node --import tsx/esm scripts/verify-session-list-metadata.ts`
- `node --import tsx/esm scripts/verify-session-index.mjs`
- `node --import tsx/esm scripts/verify-session-browser.mjs`
- `node --import tsx/esm scripts/verify-session-preview.ts`（Rust/WASM経路と`DSH_TUI_SESSION_RUST=0`のTS経路）
- 12ケースのセッションログ（spliced、画像のみ、malformed、破損末尾、復旧、プレビュー、タイトル出所など）でdigest・復旧・追記・プレビューのRustとTSの出力差分0
- `node --import tsx/esm scripts/verify-markdown-render.tsx`
- `node --import tsx/esm scripts/verify-markdown-token-coverage.ts`
- `node --import tsx/esm scripts/verify-markdown-filelink-ansi.ts`
- `node --import tsx/esm scripts/verify-osc8-sanitize.tsx`
- `node --import tsx/esm scripts/verify-markdown-batch-d.tsx`
- `node --import tsx/esm scripts/verify-markdown-typed-decoration.tsx`
- `DSH_TUI_MARKDOWN_RUST=0 node --import tsx/esm scripts/verify-markdown-render.tsx`
- 19件のXMLタグ入力と481件のANSI入力で、RustとTSの出力差分0
- termio Parserは49ケース（SGR・CSI・OSC・ESC・BEL・ストリーミング・リセット）、1500件のランダム入力、Unicode 132ケースで、RustとTSのアクション・style・inLink・linkUrlの差分0
- `node --import tsx/esm scripts/verify-string-perf-equivalence.ts`（Rust経路と`DSH_TUI_WIDTH_RUST=0`）
- `node --import tsx/esm scripts/verify-cjk-truncate.tsx`
- `node --import tsx/esm scripts/verify-wrap-cjk.tsx`
- `node --import tsx/esm scripts/verify-wrap-exact-fill.tsx`
- `node --import tsx/esm scripts/verify-text-wrap-geometry.tsx`
- `node --import tsx/esm scripts/verify-component-wrap-exact-fill.tsx`
- `node --import tsx/esm scripts/verify-divider-width.tsx`
- 長い文字列838ケースの`stringWidth`/`graphemeGridWidth`と、切り詰め3000ケースでRustとTSの出力差分0
- `wrapText`のtruncate系モードは、安全文字種500ケース（10500出力）と全BMP文字混在509ケース（10689出力）でRustとTSの出力差分0
- `node --import tsx/esm scripts/verify-text-measure-cache.ts`
- `node --import tsx/esm scripts/verify-text-wrap-geometry.tsx`
- `node --import tsx/esm scripts/verify-inline-shrink-to-fit.tsx`
- `node scripts/verify-shrink.mjs`
- `node --import tsx/esm scripts/verify-overlay-occlusion.tsx`
- `node --import tsx/esm scripts/verify-text-paint-budget.tsx`
- `node --import tsx/esm scripts/verify-text-viewport-paint.ts`
- `node --import tsx/esm scripts/bench-yoga.tsx`
- `node --import tsx/esm scripts/verify-clipboard.mjs`（Rust経路と`DSH_TUI_BMP_RUST=0`）
- `pnpm run verify:image-downsample`（Rust経路と`DSH_TUI_BMP_RUST=0`）

LaTeXレンダラーは110件の入力についてRust/WASMとTS実装の出力を比較し、差分がないことを確認した。5000回実行の比較では、単純な式はほぼ同等、複雑な表示式で10〜30%程度、行列で約40%短縮した。

`pnpm run verify:image-preview`は全チェック通過の出力後にプロセスが終了しない挙動がこの環境で再現する。Rust経路と`DSH_TUI_IMAGE_RUST=0`のどちらでも同じ挙動だったため、既存の終了ハングと判断している。

## 検証用プロファイル

既存の`~/.dsh/profiles/dsh-tui`は変更せず、検証専用の新規プロファイル`~/.dsh/profiles/dsh-tui-rust`を使用する。

| 項目 | 内容 |
| --- | --- |
| プロファイル | `$DSH_HOME/profiles/dsh-tui-rust` |
| 設定 | `dsh-tui`の`cordis.patch.yml`、`cordis.yml`、`web-search-duckduckgo.mjs`、`pnpm-workspace.yaml`、`compatibility.json`をコピー |
| 認証情報 | 同じ`$DSH_HOME/.credentials.yaml`を共有 |
| パッケージ | リポジトリのローカルビルドを`dsh-tui-0.24.0-local.tgz`としてプロファイル内へ同梱 |
| 起動 | `dsh --profile dsh-tui-rust` |
| 確認 | 元のプロバイダー設定（`open-design`など）が読み込まれ、元のランディング画面で起動し、認証拒否なしで操作できた |

検証では元の`dsh-tui`プロファイルを変更せず、既存の共有設定も書き換えない。Rustパッケージを更新する場合は、リポジトリを再パックして新しい検証用プロファイルへ入れ直す。

## Rust化の対象

描画層はTSXのまま維持し、CPU負荷が高く描画層から切り離せるバックエンド処理を優先する。

| 優先 | 対象 | 状態 |
| --- | --- | --- |
| 3 | Sixel画像の量子化・透明マスク・Sixelエンコード（`src/ink/sixel-codec.ts`） | Rustバイナリで実装済み |
| 2 | LaTeX数式レンダラー（`src/terminal-utils/latex.ts`） | Rust/WASMで実装済み |
| 1 | セッション・CodexロールアウトのJSONL解析（`src/dsh-adapter/sessions/digest.ts`、`src/backends/codex/rollout-preview.ts`） | digest・Codexプレビュー・パック済み行の検証と展開・イベントフィルタと継承prefix skipをRust/WASMで実装済み。ファイルI/O・zstd展開・Claudeのtranscript読み込み/replayはTS実装 |
| 4 | Markdown解析・シンタックスハイライト（`src/terminal-utils/markdown.ts`、`syntaxRuns.ts`、`cliHighlight.ts`） | プロンプトXMLタグ除去とANSIラン解析をRust/WASMで実装済み。markedとhighlight.js本体はTS |
| 5 | 入力キー解析・端末エスケープ解析（`src/ink/parse-keypress.ts`、`src/ink/termio/*`） | 入力トークナイザ、ESC系キーシーケンス解析、`Ansi.tsx`向けANSIテキスト解析、termio Parserの全アクションをRust/WASMで実装済み。`parseMultipleKeypresses`の状態管理はTS |
| 6 | テキスト幅計算・折返し（`src/ink/stringWidth.ts`、`wrap-text.ts`） | 全文字列の表示幅計算、`truncateToWidth`、`sliceAnsi`、`wrapAnsi`、`wrapText`のtruncate系モードをRust/WASMで実装済み |
| 7 | 残りの画像処理（`src/utils/bmp.ts`など） | BMP/DIB→PNG変換をRust/WASMで実装済み |
| 8 | ツールカードの差分計算（`src/components/SplitDiffView.tsx`、`approvalDiffLines.ts`、`diffPatch.ts`、`AssistantToolUseMessage.tsx`） | `diffLines`、`diffWords`、`structuredPatch`、`parsePatch`をRust/WASMで実装済み |
| 9 | Yogaフレックスボックスレイアウト（`src/native-ts/yoga-layout/index.ts`） | ノードツリー・スタイル・measureコールバック・レイアウト計算をRust/WASMで実装済み |

## 残った移植項目

| 番号 | 対象 | 現在の実装 | リスク・理由 | 次の一手 |
| --- | --- | --- | --- | --- |
| 1 | Markdown字句解析（`src/terminal-utils/markdown.ts`、`StreamingMarkdown.tsx`） | TSの`marked` | 高。外部ライブラリ規模で、math・CJK強調の拡張トークンとトークン種別の回帰テストがある | TSのまま維持する。移植する場合は対象機能を絞って別作業にする |
| 2 | Markdown ANSI整形（`markdown.ts`の`dispatch`と各レンダラー） | TS | 中〜高。テーマ色、OSC 8リンク、ファイルパス・イシュー参照、数式レンダリングと結合している | TSのまま維持する。移植時はテーマ・リンク・数式の受け渡しを先に設計する |
| 3 | シンタックスハイライト本体（`cliHighlight.ts`、`syntaxRuns.ts`） | TSの`cli-highlight`と`highlight.js` | 高。highlight.jsの言語定義とテーマ変換が大きく、出力の一致検証も広い | TSのまま維持する。対応言語を限定する場合も別作業として扱う |
| 4 | Markdown拡張トークナイザ（`math.ts`、`cjk-emphasis.ts`） | TS | 中。`marked`の拡張APIから呼ばれ、コードスパンやストリーミング境界の判定を持つ | lexer本体を移植する場合に一緒に検討する |
| 5 | キー入力の状態管理（`parse-keypress.ts`の`parseMultipleKeypresses`） | TS | 高。win32入力、paste、マウス保持、端末応答保持の状態機械とタイマーを持つ | プロファイルでボトルネックを確認するまで着手しない |
| 6 | キー入力の非ESC高速経路（`parse-keypress.ts`） | TS | 低。ESCを含まない単一文字入力をWASM呼び出しなしで処理する意図的な経路 | TSのまま維持する |
| 7 | `wrapAnsi`のストリーミング用スロット（`wrapAnsi.ts`） | TS | 低。状態は小さいが、移植すると入力全体を毎回WASMへ渡す必要があり、末尾だけ再折返しする利点がなくなる | TSのまま維持する |
| 8 | 文字列幅・折返しのフォールバック（`stringWidth.ts`、`wrap-text.ts`、`wrapAnsi.ts`） | TS | 低。`Intl.Segmenter`、孤立サロゲート、U+094D、特殊文字種の境界ケースを担当する | TSフォールバックとして維持する |
| 9 | Rust成果物の配布（WASMとSixelバイナリ） | npmパッケージへ同梱済み（`lib/rust`） | なし | プラットフォームを増やす場合は、対応する`dsh-tui-image-<platform>-<arch>`を追加する |

低リスク候補のうち、非ESCキー入力の高速経路、`wrapAnsi`のストリーミング用スロット、文字列幅・折返しのフォールバックはTSのまま維持する。

## `/update`

このフォークの`/update`は、`puyokura/dsh-TUI-rs`のGitHub Releaseで配布される`dsh-tui-<version>.tgz`を更新元にする。GitHub APIの`releases/latest`で最新版とtarballアセットを確認し、プロファイル更新では`dsh plugin --profile <profile> add <tarball URL>`を実行する。リリース取得に失敗した場合はnpm registryへフォールバックするが、インストール元がこのフォークの場合は上流の同名パッケージへ置き換えない。スタンドアロン実行では同じリポジトリのリリースアセットと`SHA256SUMS`を使う。タグをpushすると`.github/workflows/release-tarball.yml`がRust成果物入りtarballをビルドし、`CHANGELOG.md`の該当版だけを本文にしてGitHub Releaseへ添付する。

## 残件

- `dsh-tui-image`の同梱はビルドしたプラットフォーム向けのみ。他のプラットフォームではTSフォールバックになるため、必要なら対応バイナリを追加する
- `dsh-rules@0.1.7`はdsh `0.4.0-rc.1`非対応としてスキップされる警告が残る（既存環境側の互換性問題）
