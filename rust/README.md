# dsh-tui Rustバックエンド

dsh-tuiの描画層はTypeScript/TSXのReact/Ink実装のまま維持し、CPU負荷の高いバックエンド処理をRustへ置き換える。現在のRust実装はSixel画像の量子化・透明マスク・Sixelエンコード、LaTeX数式レンダラー、Markdown前処理とANSIラン解析、ANSIトークナイズ・グラフェム分割・スタイル差分・ANSI文字列スライス・ANSI付き折返し・ANSIテキスト解析・termioパーサーの意味アクション生成、端末入力トークナイズ・キーシーケンス解析、表示幅計算と切り詰め、テキスト差分計算、Yogaフレックスボックスレイアウト、BMP/DIBからPNGへの変換、トークン推定・activity出力行正規化・サブエージェント出力末尾分割・ライブ出力末尾正規化・working-activityのテキスト整形・ナレーション抽出、Claudeサブエージェント結果解析・Grep結果解析・ナレーション抽出・メンション解析・行範囲スライス、trajectoryのpreview整形、長文プレビューの打ち切り、レガシー差分の重複併合、semver比較、レンダー用テキストのサニタイズ、検索スニペットのハイライト再マップと予算内クリップを担当する。セッションログ・Claudeトランスクリプト・Codexロールアウト・他エージェント移行履歴のJSONL解析、画像ヘッダ解析、Codex RPCの行分割はTypeScript実装を使う。最終更新: 2026-12-31。

## 現在の状態

| 項目 | 状態 |
| --- | --- |
| 描画層 | TypeScript/TSXのReact/Ink実装 |
| Rust実装 | Sixel画像のパレット量子化・透明マスク・Sixelエンコード（`dsh-tui-image`）、LaTeX数式レンダラー（`dsh-tui-math`）、トークン推定・activity行正規化・working-activityのテキスト整形・ナレーション抽出・Claudeサブエージェント結果解析・Grep結果解析・trajectory preview整形・長文プレビューの打ち切り・レガシー差分の重複併合・semver比較・サニタイズ・検索スニペットのハイライト再マップと予算内クリップ（`dsh-tui-session`）、Markdown前処理・ANSIラン解析（`dsh-tui-markdown`）、ANSIトークナイズ・グラフェム分割・スタイル差分・ANSIスライス・ANSI付き折返し・ANSIテキスト解析・termioパーサーの意味アクション生成・端末入力トークナイズ・キーシーケンス解析（`dsh-tui-ansi`）、表示幅計算・切り詰め（`dsh-tui-width`、共通処理は`dsh-tui-text`）、テキスト差分計算（`dsh-tui-diff`）、Yogaフレックスボックスレイアウト（`dsh-tui-yoga`）、BMP/DIB→PNG変換（`dsh-tui-bmp`） |
| 対象バージョン | dsh-tui `0.24.0`、dsh `0.4.0-rc.1` |
| ビルド | `pnpm build:rust`でWASMとSixelヘルパーをビルドし、`pnpm compile`が`lib/rust`へ同梱する |
| 配布 | npmパッケージにWASM 8件とホスト向けSixelヘルパー`lib/rust/bin/dsh-tui-image-<platform>-<arch>`を同梱する |
| フォールバック | 成果物がない環境や`DSH_TUI_*_RUST=0`ではTS実装・従来のsharp＋`sixel`経路を使う |

Rust/WASMを呼ぶ各ブリッジは、UTF-8へエンコードする前に`String.prototype.isWellFormed()`で孤立サロゲートを判定し、含む場合はTS実装へフォールバックする。

## ファイル構成

| パス | 内容 |
| --- | --- |
| `rust/Cargo.toml` | ワークスペース（`dsh-tui-image`、`crates/dsh-tui-math`、`crates/dsh-tui-session`、`crates/dsh-tui-markdown`、`crates/dsh-tui-text`、`crates/dsh-tui-ansi`、`crates/dsh-tui-width`、`crates/dsh-tui-diff`、`crates/dsh-tui-yoga`、`crates/dsh-tui-bmp`、`vendor/yoga-layout-rs`） |
| `rust/src/main.rs` | RGBA入力の量子化・透明マスク・Sixelエンコード・バイナリプロトコル |
| `rust/crates/dsh-tui-math/` | LaTeXパーサー・レイアウト・WebAssemblyエクスポート |
| `rust/crates/dsh-tui-session/` | trajectoryのpreview整形、activity補助・高密度ストリーミング行分割、サブエージェント出力末尾分割、ライブ出力末尾、working-activityのサニタイズ・幅切り詰め・トークン推定・ナレーション抽出、Claudeサブエージェント結果解析・Grep結果解析、メンション解析、行範囲スライス、長文プレビューの打ち切り、レガシー差分の重複併合、semver比較、単一行・複数行ブロックのサニタイズ、検索スニペットのハイライト再マップと予算内クリップ |
| `rust/crates/dsh-tui-markdown/` | プロンプトXMLタグ除去、ANSI SGRラン解析と行分割（UTF-16LEオフセットのスパン返却） |
| `rust/crates/dsh-tui-text/` | 文字幅計算・グラフェム分割・安全grapheme幅判定の共通Rustライブラリ |
| `rust/crates/dsh-tui-ansi/` | ANSIシーケンスのトークナイズ、スタイル縮約、グラフェム分割、ANSIスタイル差分、ANSIスライス、ANSI付き折返し、ANSIテキストのスタイル・リンク解析、termioパーサーの意味アクション生成、端末入力のストリーミングトークナイズ、キーシーケンス解析 |
| `rust/crates/dsh-tui-width/` | UTF-16入力の簡易幅計算、全文字列の幅計算、末尾・先頭・中央省略の安全切り詰め、相対パスの省略切り詰め、安全文字列の折返しのWebAssemblyエクスポート |
| `rust/crates/dsh-tui-diff/` | jsdiff互換の行・単語差分、構造化パッチ生成、unified diffパース |
| `rust/crates/dsh-tui-yoga/` | Yogaノードツリー・スタイル・measureコールバック・レイアウト結果のWebAssemblyエクスポート |
| `rust/vendor/yoga-layout-rs/` | Yoga 3.2.1互換の純Rustレイアウト実装。TS版と同じ倍精度で計算するよう`f64`化し、`FitContent`のflex解決と列主軸のbasis計測をTS版に合わせて調整。`measured()`と`is_measured()`を公開 |
| `rust/crates/dsh-tui-bmp/` | BMP/DIBの検証、画素のRGB/RGBA変換、PNGエンコード |
| `src/ink/sixel-codec.ts` | sharpでリサイズ/合成したRGBAをRustへ渡し、量子化結果をキャッシュして、RustでSixel文字列を生成する。バイナリ未検出・失敗時は従来経路 |
| `src/terminal-utils/latex-rust.ts` | WASMの読み込みと同期呼び出し |
| `src/terminal-utils/latex.ts` | Rust/WASMが利用可能ならRust実装を呼び、なければTS実装へフォールバック |
| `src/channel/activity-rust.ts` | activity出力行・ファイル末尾行・subagent確定行・高密度ストリーミング行のRust正規化 |
| `src/channel/usage-rust.ts` | スクリプト別トークン推定のRust呼び出し |
| `src/channel/sanitize-rust.ts` | レンダー用テキストのサニタイズ・セル上限・検索スニペットのハイライト再マップとクリップ・コマンドレポート整形のRust呼び出し |
| `src/dsh-adapter/working-activity/status-rust.ts` | working-activityのテキスト整形・トークン推定・ナレーション抽出のRust呼び出し |
| `src/backends/claude/handback-rust.ts` | Claudeサブエージェントhand-back結果のusage・レポート解析のRust呼び出し |
| `src/backends/claude/grep-rust.ts` | Claude Grep結果のファイル別解析をRustオフセットから復元する呼び出し |
| `src/backends/claude/narration-rust.ts` | Claudeの先頭行ナレーション抽出のUTF-16LE Rust呼び出し |
| `src/utils/preview-rust.ts` | 長文プレビューの空白折畳・indented preview整形のRust呼び出し |
| `src/channel/overlap-rust.ts` | レガシー差分の重複プレフィックス併合をUTF-16単位で計算するRust呼び出し |
| `src/utils/session-wasm.ts` | `dsh_tui_session.wasm`の共通ローダー |
| `src/utils/semver-rust.ts` | semver優先順位比較のRust呼び出し |
| `src/terminal-utils/markdown-rust.ts` | MarkdownWASMの読み込みとXMLタグ除去・ANSIラン解析（スパン復元と旧JSONフォールバック）の呼び出し |
| `src/ink/ansi-rust.ts` | ANSI WASMの読み込みと行クラスタリング・スタイル差分・ANSIスライス・折返し・ANSIテキスト解析・termioパーサーの呼び出し |
| `src/ink/Ansi.tsx` | Rust/WASMが利用可能ならRustのANSIテキスト解析を使い、なければtermio Parser（Rust/WASMまたはTS）へフォールバック |
| `src/ink/termio/tokenize.ts` | Rust/WASMが利用可能ならRustの入力トークナイザを呼び、なければTS実装へフォールバック |
| `src/ink/termio/parser.ts` | トークン列とパーサー状態をRust/WASMの意味アクション生成へ渡し、失敗時はTS実装へフォールバック |
| `src/ink/parse-keypress.ts` | ESCを含むキーシーケンスをRustのキー解析へ委譲し、単一文字入力はTSの高速経路を使う |
| `src/ink/stringWidth-rust.ts` | 幅計算WASMの読み込みと幅・切り詰め・安全切り詰め・相対パス切り詰め・折返し呼び出し |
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

# セッション補助・テキスト処理（WebAssembly）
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

Sixelの生成物は`rust/target/release/dsh-tui-image`、LaTeXの生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_math.wasm`、セッション補助の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_session.wasm`、Markdown補助の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_markdown.wasm`、ANSI解析の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_ansi.wasm`、差分計算の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_diff.wasm`、Yogaレイアウトの生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_yoga.wasm`、幅計算の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_width.wasm`、BMP変換の生成物は`rust/target/wasm32-unknown-unknown/release/dsh_tui_bmp.wasm`。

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

## セッション補助・テキスト処理

`rust/crates/dsh-tui-session`はWebAssemblyとしてビルドし、activity補助、セッションログ補助、バックエンド診断、テキスト整形を担当する。
- activity補助: `activity_output_tail_lines`（8,192文字以上）と`activity_file_tail_lines`（2,048文字以上）でイベント出力・ファイル末尾を正規化する。どちらも末尾から必要行だけを逆走査し、CRLF分割・JS末尾空白トリム・空行除外・最後の`max_lines`行保持を行い、ファイル末尾は各物理行の最後の単独CR以降を最新形として残す。`activity_output_tail_lines_utf16`と`activity_file_tail_lines_utf16`は同じ規則をUTF-16LEコード単位で実行する。UTF-16LE版は改行と単独CRの位置を`memchr`/`memrchr`で探索し、探索区間の端16コード単位を先に直接走査する。TS側は`isWellFormed()`を確認してから、`Buffer.byteLength(text,'utf8') > text.length`ならUTF-16LE版、そうでなければUTF-8版を選び、返却は行数と各行の長さをu32 LEで前置したUTF-8またはUTF-16LEバイナリとしてJSONを経由せず復号する。短い入力はTS実装で処理する
- ジョブ出力: `jobs_output_tail_lines`は`job_output`の末尾から逆方向に必要行だけを走査し、CRLF分割・JS末尾空白トリム・空行と`[status: …]`行の除外を行い、最後の`max_lines`行だけを長さ前置UTF-8行テーブルで返す。`jobs_kernel_output`はカーネル出力チャンクを同じ逆走査で処理し、最後の`max_lines`行、最初の保持行がチャンク先頭行かを示すu8フラグ、次の部分行を返す。`jobs_output_tail_lines_utf16`と`jobs_kernel_output_utf16`は同じ規則をUTF-16LEコード単位で実行する。UTF-16LE版は改行と単独CRの位置を`memchr`/`memrchr`で探索し、探索区間の端16コード単位を先に直接走査する。TS側は`isWellFormed()`を確認してから、`Buffer.byteLength(text,'utf8') > text.length`ならUTF-16LE版、そうでなければUTF-8版を渡し、`onOutputSeen`と`onKernelOutput`で8,192文字以上の複数行入力にRustを使う。単一行はネイティブの`indexOf`・`trimEnd`・`slice`で処理し、それ未満・孤立サロゲート・WASMなし・不正な`maxLines`はTS実装を使う。`jobs_kernel_output`は末尾の改行を部分行に含めず、改行のない部分行は最後の単独CR以降だけを残す
- subagent確定行: `activity_commit_lines`は入力末尾から`max_events`個の改行区間だけを逆走査し、JS空白のみの行を除き、各行を`max_chars` UTF-16単位でサロゲートペアを割らずに省略記号付きで切り詰める。`activity_commit_lines_utf16`は同じ処理をUTF-16LEコード単位で行う。UTF-16LE版は改行と単独CRの位置を`memchr`/`memrchr`で探索し、探索区間の端16コード単位を先に直接走査する。返却は長さ前置の行テーブル。TS側の`commitText`は64KB以上かつ先頭4,096文字に256行以上（512KB以上では64行以上）の密な複数行入力をRustへ渡し、うち非ASCIIを含む場合はUTF-16LE版を使う。長行中心・小入力・孤立サロゲート・WASMなしはTS実装を使う
- ストリーミング出力: `activity_stream_split`は追記前の未完行と新チャンクを連結したUTF-8テキストを分割し、先頭行・末尾の部分行（改行なしのときは先頭行のみ）と、最後の`max_lines`個の中間行を返す。`activity_stream_split_utf16`は同じ処理をUTF-16LEコード単位で行う。先頭・末尾の改行と改行数は`memchr_iter`でUTF-16LEバイト列から集計し、中間行の逆方向探索は`memrchr`を使う。UTF-16LE版は改行と単独CRの位置を`memchr`/`memrchr`で探索し、探索区間の端16コード単位を先に直接走査する。先頭行・中間行・部分行はそれぞれ`max_chars` UTF-16単位でサロゲートペアを割らずに省略記号付きで切り詰め、空行とCRLFの内容を保持する。返却は`u8 has_newline`＋`u32 first_len`＋先頭行＋`u32 total_middle`＋`u32 kept_count`＋各行の`(u32 len, 行データ)`＋`u32 rest_len`＋部分行。TS側の`appendText`は4,096文字以上かつ先頭4,096文字に16改行以上あるチャンクを一括反映し、さらに220改行以上（行長が短い高密度入力）の場合だけRustを使う。Rust経路は`Buffer.byteLength(text,'utf8') > text.length`ならUTF-16LE版、そうでなければUTF-8版を選ぶ。改行のない追記は分割せず末尾行を直接更新し、通常密度の複数行はTSの`split('\n')`一括処理を使う。カスタム時計では省略した中間行分の`now()`呼び出しを再現し、イベントの`at`順序を保つ
- サブエージェント出力: `tail_split_lines_utf8`はUTF-8テキストの最後の`max_lines`個の`\n`区間を、`tail_split_lines_utf16`はUTF-16LEコード単位を末尾から走査して最後の`max_lines`個の`\n`区間を、空行や行内容を変えずに長さ前置の行テーブルで返す。UTF-16LE版は`memrchr`で改行を逆方向に探索し、探索区間の端16コード単位を先に直接走査する。DSHの`settleAssistant`は200,000文字以上かつ先頭1,024文字に16改行以上ある入力だけRustを使い、`Buffer.byteLength(text,'utf8') > text.length`ならUTF-16LE版、そうでなければUTF-8版を使う。小入力・長行中心・孤立サロゲート・WASMなしはTSの`split('\n').slice(-160)`を使う。`settleAssistant`は行ごとに`outputEvents.map`を繰り返さず、ブロック単位で160行上限へ一括反映する
- ライブ出力: `append_live_output`は旧末尾と新チャンクのUTF-8連結（`tail_len`で分割）を受け取り、200行・16,384 UTF-16コード単位の上限で先頭行・文字を落とした末尾を返す。返却は`u32 breaks`＋`u32 text_len`＋`f64 dropped`＋UTF-8末尾。`breaks`は保持テキスト内の改行数、`dropped`は先頭から落とした行数・改行数をこれまでの値へ加算したもの。行上限は先頭から落とす代わりに末尾から必要な改行数を逆走査し、文字上限はサロゲートペアを割らない位置で開始する。TSブリッジは`isWellFormed()`を確認して旧末尾とチャンクを別々にUTF-8化し、Rustへ連結して渡す。`appendLiveOutput`は256文字以上かつ先頭1,024文字に128改行以上、または8,192文字以上で48改行以上の密なチャンクだけRustを使い、散文・長行・小入力・孤立サロゲート・WASMなしはTS実装を使う
- working-activity: `activity_sanitize_fragment_utf16`、`activity_sanitize_fragment_shorten_utf16`、`activity_shorten`、`activity_cut_to_width`、`activity_estimate_tokens`、`activity_extract_narration_utf16`でフラグメント整形・結合短縮・幅切り詰め・トークン推定・ナレーション抽出を行う。`activity_sanitize_fragment_shorten_utf16`はOSC開始（ESC]）を含まないUTF-16LE入力を制御文字・空白畳み込み・前後トリムしながら先頭から処理し、64文字から倍々の間隔でgrapheme幅を確認して上限+8を超えた時点で`shorten`の結果を返す。CSI（ESC[...m）は結合路でスキップする。OSC開始（ESC]）、U+094D、孤立サロゲート、非有限上限は`-1`を返してTS側の`activity_sanitize_fragment_utf16`と`activity_shorten`へフォールバックする。`sanitizeFragment`はUTF-16LEコード単位の入出力で、512文字以上の場合にRustを使う。ESCを含まない入力はOSC/CSI走査を省き、制御文字置換・空白畳み込み・トリムを1パスで行う。入力にESC・制御文字・ASCII単一スペース以外のJS空白・連続スペース・前後スペースがなく整形結果が入力と同一になる場合、`activity_sanitize_fragment_utf16`は`-2`を返し、TSブリッジは元の文字列をそのまま返す。`shorten`はUTF-8入力のgraphemeを上限幅に達するまで走査し、上限を超えた時点で残りを読まずに省略記号付き結果を返す。4,096文字超かつ上限4,096以下の入力ではU+094Dを走査したgrapheme単位で検出し、上限内に収まる場合は全文を確認する。`cutToWidth`は2,048文字以下、`estimateTokens`は32K文字以上でRustを使う。`cut_to_width`は印字可能ASCIIを1文字1セルとして直接走査する。`activity_extract_narration_utf16`はUTF-16LEのバッファから行頭の`⏵`を後方探索し、その行をANSI除去・空白畳み込み・トリムし、最初の文境界または漢字直後の英語散文境界までを80セルに収め、末尾の句読点を除いて返す。`extractNarration`はマーカーを含む8〜1,024文字のバッファでRustを使い、範囲外・孤立サロゲート・U+094D・マーカーなしはTS経路を使う
- トークン推定: `estimate_tokens_fraction`はUTF-16コード単位入力を受け取り、ASCII・かな・カタカナ・CJK漢字・その他のコードポイントを分類して小数トークン数を返す。UTF-8への変換を省き、かな・カタカナ・CJK漢字は先頭で判定する。TS側は256コード単位以上かつ非ASCIIの場合にRustを使う
- 長文プレビュー: `preview_flat_prefix_utf16`で空白を折り畳み、上限到達時に早期打ち切りする。UTF-16LEコード単位の入力を受け取ってUTF-16LEの先頭結果を返す。`preview_flat_capped_utf16`は同じ走査で上限までの切り詰めと省略記号付与まで行い、TS側のBuffer再コピーを省く。`preview`は8,192文字以上で整数かつ`limit < text.length`の場合は`previewFlatFast`で先頭からJS空白を畳みながら上限までの出力だけを組み立て、上限を超えた非空白で切り詰めを確定する。高速走査が長い空白連続で完了できない場合は512文字以上の経路へフォールバックする。512文字以上では先頭256コード単位に非ASCIIを含む入力または空白を含む入力でRustを使い、ASCIIの空白なし入力は置換せず直接クリップする。trajectoryの`previewText`は切り出した窓が64文字以上で先頭128文字以内に空白を含む場合にRustを使う
- indented preview: `preview_indented_utf8`と`preview_indented_utf16`はCR/LFの連続を1つの空白へ畳み、末尾のJS空白を除き、先頭のインデントを保ったままUTF-16コード単位の上限で切り詰めて省略記号を付ける。空行はNBSPを返す。前者はUTF-8のASCII入力、後者はUTF-16LEの非ASCII入力を処理する。`previewIndented`は1,024文字以上で、整数かつ`0 <= limit < text.length`の場合は先頭からCR/LFを1スペースへ畳みながら上限までの出力だけを組み立て、上限を超えた非空白を確認した時点で切り詰めを確定する。整数でない上限・上限が入力長以上・長い空白や改行の連続で4,096単位を超える場合は、ASCIIならUTF-8版、非ASCIIならUTF-16LE版のRustを使い、孤立サロゲートやWASMなしはTS実装を使う
- Claudeサブエージェント結果: `claude_parse_hand_back`は`The report follows:`マーカー以降を取り出し、末尾の`agentId: ...`と全`<usage>...</usage>`ブロックを除き、各行頭の2スペースを外してJS trimする。`<usage>`から`subagent_tokens`／`total_tokens`、`tool_uses`、`duration_ms`を数値で抽出する。`claude_parse_hand_back`はUTF-8入力を、`claude_parse_hand_back_utf16`はUTF-16LEコード単位を処理し、どちらも3つのf64 LE（値なしはNaN）＋u32 LE要約長＋要約（UTF-8またはUTF-16LE）を返す。`resultOutcome`は256コード単位以上のASCII結果と512コード単位以上の非ASCII結果でRustを使い、小さい入力・孤立サロゲート・WASMなしはTS実装を使う
- Claude Grep結果: `parse_grep_matches`はUTF-16LE入力を走査し、`path:line:text`を初出順のファイルへまとめる。ASCIIの改行とコロンの位置は`memchr`で探索し、探索区間の先頭16コード単位を先に直接走査する。CR・U+2028・U+2029はコード単位を1パスで走査して検査する。返却はu32 LEのファイル数、各ファイルの`(パス開始, パス終了, 一致数)`、各一致の`(行番号, 行開始, 行終了)`のUTF-16コード単位オフセット。TS側は元の文字列をsliceしてパス・行文字列を作る。`grepMatches`は512コード単位以上でRustを使い、小さい入力・`:\d`を含まない入力・CR/U+2028/U+2029・行番号がu32を超える入力・WASMなしはTS実装を使う
- Claudeナレーション: `claude_narration_prefix_utf16`は先頭4,096 UTF-16コード単位までの先頭行候補を受け取り、先頭のJS空白を除いて`⏵`で始まる場合だけC0/DEL制御文字を除き、121文字目で早期終了して120文字＋省略記号を返す。返却は`u8 status`（0=なし、1=本文、2=続きが必要）＋`u32 byte_len`＋UTF-16LE本文。`narrationOf`は先頭行が1,024コード単位以上なら先頭4,096コード単位（サロゲートペアを割らない位置）を渡し、status 2やWASMなし・孤立サロゲートではTSで先頭行全体を処理する。1,024コード単位未満の短い先頭行はTS実装を使う
- メンション解析: `extract_mentions_utf16`はUTF-16LE入力を走査し、空白境界の`@`トークン（非引用・二重引用符付き）と末尾の`#L<digits>[-<digits>]`行範囲を初出順に重複除外して返す。`@`と`"`の探索は`memchr`、`#L`の逆方向探索は`memrchr`で行い、探索区間の端16コード単位を先に直接走査する。返却はu32 LEの件数と、各件の`(start, end, path_start, path_end)`のu32 LE＋`start_line, end_line`のf64 LE（行範囲なしはNaN）の32バイト。TS側は元の文字列をsliceして`path`/`literal`を作り、行番号はJS Numberと同じf64値を使う。`extractMentions`は512〜65,536文字では`@`が8個以上の入力でRustを使い、65,536文字超では先頭・中央・末尾の各4,096文字区間に64個以上の`@`がある高密度入力をRustで解析する。疎な長文・小入力・孤立サロゲート・WASMなしはTS実装を使う
- 行範囲スライス: `slice_lines_utf8`はUTF-8テキストから、`slice_lines_utf16`はUTF-16LEコード単位から1-based包括の行範囲を抽出する。返却は`found` u8＋`line_count` u32＋`end_line` u32＋`body_len` u32＋本文（UTF-8またはUTF-16LE）で、`drop_trailing_empty`で末尾改行が生むphantom行を残すメンション添付と除くIDE選択を切り替える。選択終了行に到達した時点で走査を打ち切るため、`line_count`はEOFまで走査した場合だけ有効（終了行で打ち切った場合は0）、`end_line`は要求終了行をファイル末尾へクランプした値。TS側の`sliceLinesRust`は`isWellFormed()`を確認し、`expandMentions`、`expandComposerMentions`（共通の`mentionRangeBody`）、IDE選択の`sliceLines`は8,192文字以上かつ先頭1,024文字に改行を含む入力でRustを使う。ASCIIは`slice_lines_utf8`、非ASCIIはUTF-16LE版を使い、UTF-8変換とJSの行配列生成を省く。小入力・改行のないデータ・孤立サロゲート・WASMなしはTS実装を使う
- フレーム再同期: `zstd_resync_frames`はZstandardの連結フレーム列を末尾に着地する境界まで再同期する。magic候補を`memchr`で走査し、候補ごとに`frame_end`でフレーム鎖をたどって入力末尾へ着地するかを判定する。失敗した候補と鎖の途中位置は`HashSet`へメモ化し、同じ位置の再走査を省く。返却は`u32 count`＋各フレームの`(u32 start, u32 end)`のLEバイナリで、着地候補がなければcount 0。TS側の`resyncFrames`はネイティブ`Buffer.indexOf`で正常チェーンをJSのまま処理し、4,096バイト以上で失敗候補が4回続くか、失敗した鎖が64フレーム以上ならRustへ委譲する。マジックなし・小入力・WASMなし・`DSH_TUI_SESSION_RUST=0`はTS走査を使う
- バックエンド診断: `diagnostics_clean_line`はTS側で4,096文字へ制限したASCII行を受け取り、ANSIのOSC/CSI/DCS/APC/PM/SOS・2バイトESCと制御文字を除去してJS trimし、明示シークレットを指定順に置換する。続けてBearerトークン、`sk-`・`AIza`・`ya29.`・`gh[pousr]_`・`github_pat_`の既知トークン、`api_key`・`token`・`password`等のラベル付き秘密、ホームパス（`/`と`\`の両形、Windows・ドライブパスは大小無視）を秘匿する。オプションは`u8 flags`＋`u32 home_len`＋ホーム＋`u32 secret_count`＋各`u32 len`＋シークレットのLEバイナリで渡し、返却はUTF-8文字列。TS側の`cleanAgentDiagnostic`は上限内の行が64文字以上かつASCIIの場合だけRustを使い、短い行・非ASCII・孤立サロゲート・WASMなし・`DSH_TUI_SESSION_RUST=0`はTS実装を使う
- レガシー差分: `text_overlap_suffix_prefix16`でUTF-16単位の重複プレフィックス併合を計算する
- semver比較: `semver_compare`で優先順位を比較する
- サニタイズ: `sanitize_clean_render`、`sanitize_clean_render_summary`、`sanitize_clean_block`、`sanitize_cap_cells`、`sanitize_highlighted_snippet`、`sanitize_command_report`で単一行・複数行ブロック・セル上限・検索スニペットのハイライト・コマンドレポートを整形する。`clean_render_parts`はANSI除去・制御文字置換・空白畳み込み・トリム・幅計測を1回の走査で行い、整形結果と切り詰め有無を同時に返す。表示幅が上限を超えた接頭辞はASCII・CJK系の高速文字ではそこで走査を打ち切る。高速文字以外が現れた後も、出力が64文字に達するごとに倍々の間隔で`width`を再計測し、上限を超えた時点で残りの入力を走査しない。`cleanRenderSummary`は64文字以上でこの経路を使い、メッセージ監視の要約は従来の2回の`cleanScalarText`（上限付きと無上限）を1回に統合する。返却は先頭1バイトのtruncatedフラグとu32 LEの長さ＋UTF-8。`clean_render`はANSI除去・制御文字置換・空白畳み込み・トリムを1回の走査で行い、入力長分の中間文字列を3本から1本へ減らす。`cap_cells`はASCII入力を`is_ascii()`で判定し、印字可能ASCIIだけで構成される場合は制御文字をバイト走査で検査して幅を文字数として直接扱い、上限内ならそのまま返し、超過時は上限セル数で直接スライスする。非ASCIIはUTF-8バイト列を直接走査し、印字可能ASCIIと3バイトの高速CJK・かな・カタカナ・ハングル・全角記号だけをコードポイントへ変換して幅を集計し、切り詰め位置も同じ走査で記録して直接スライスする。`needs_js_width`対象のコードポイントと高速文字以外が現れた場合は従来の汎用幅計算へフォールバックする。`clean_render`と`cap_cells`は64文字以上、`clean_block`は512文字以上、`command_report`はASCIIでは2,048文字以上、非ASCIIでは256文字以上で先頭128文字が安全文字集合に含まれる場合にRustを使う。安全文字集合はASCII・ラテン拡張・一般句読点・矢印・罫線・点字・かな・カタカナ・CJK漢字・ハングル・全角記号を含む。安全集合外の文字を含む行はTSへフォールバックする。`command_report`は末尾の改行を1つ除き、65,536コード単位・200行・4,000セルで上限をかけ、ANSI/制御文字を平坦化する。返却は先頭1バイトのtruncatedフラグと行数＋長さ前置UTF-8行テーブル。切り詰めは`dsh-tui-text`の`grapheme_width`で既に分割済みのgrapheme幅を使い、1文字ごとの再分割を避ける。`sanitize_clean_block`は行数と各行の長さをu32 LEで前置したUTF-8バイナリを返す
- 検索スニペット: `sanitize_highlighted_snippet`と`sanitize_clip_highlighted_snippet`は、範囲を`u32 count`と`(u32 start, u32 end)`のLEバイナリで受け取る。前者は`u32 text_len`＋UTF-8＋`u32 count`＋`(start, end)`、後者は`f64 width`＋`u32 segment_count`＋`(u8 highlighted, u32 byte_len, UTF-8)`のバイナリを返す。`highlighted_snippet_parts`はUTF-8バイト走査でANSI/bidi除去範囲とUTF-16 boundaryを作り、`Vec<char>`変換とtrimの再コピーを避ける。ハイライト範囲の出力オフセットは1回の文字走査で解決し、ASCII出力ではバイト位置を直接使う。クリップはANSI除去、ハイライト範囲再マップ、grapheme幅計算、ハイライト中心のウィンドウ調整、セグメント結合を1回のWASM呼び出しで行う。単一コードポイントは補助平面・絵文字を含めてRustで計測し、JS幅と一致しない6コードポイント（U+3030、U+303D、U+3297、U+3299、U+1F202、U+1F237）だけTSへフォールバックする。複数コードポイントは、絵文字プレゼンテーションの絵文字シーケンス（ZWJ・肌色・タグ・国旗・VS・キーキャップを含む）と、先頭以外が安全な結合記号ブロック（U+0300〜U+036F、U+1AB0〜U+1AFF、U+1DC0〜U+1DFF、U+20D0〜U+20FF、U+FE00〜U+FE0F、U+FE20〜U+FE2F、U+E0100〜U+E01EF）だけのgraphemeをRustで計測し、それ以外の複数コードポイントgraphemeはTS実装へフォールバックする。再マップはASCII/ANSIでは96文字以上、それ以外は128文字以上、128文字以上は文字種を問わずRustを使う。`SnippetSpan`は`u32`固定の5フィールド（`start`、`end`、`start_unit`、`cell_start`、`cell_end`）で、セル幅は開始・終了セルから導出し、ハイライト重なりと最初のハイライトの終端もスパン構築と同じ1パスで求める。スパン1件のサイズはwasm32で28バイトから20バイト、64ビットネイティブで56バイトから20バイトへ縮む
- ABI: `alloc`、`dealloc`、`activity_output_tail_lines`、`activity_file_tail_lines`、`activity_output_tail_lines_utf16`、`activity_file_tail_lines_utf16`、`activity_commit_lines`、`activity_commit_lines_utf16`、`activity_stream_split`、`activity_stream_split_utf16`、`jobs_output_tail_lines`、`jobs_kernel_output`、`jobs_output_tail_lines_utf16`、`jobs_kernel_output_utf16`、`preview_flat_prefix_utf16`、`preview_flat_capped_utf16`、`preview_indented_utf8`、`preview_indented_utf16`、`estimate_tokens_fraction`、`semver_compare`、`activity_sanitize_fragment_utf16`、`activity_sanitize_fragment_shorten_utf16`、`activity_extract_narration_utf16`、`activity_shorten`、`activity_cut_to_width`、`activity_estimate_tokens`、`claude_parse_hand_back`、`claude_parse_hand_back_utf16`、`claude_narration_prefix_utf16`、`parse_grep_matches`、`extract_mentions_utf16`、`append_live_output`、`slice_lines_utf8`、`slice_lines_utf16`、`tail_split_lines_utf8`、`tail_split_lines_utf16`、`zstd_resync_frames`、`diagnostics_clean_line`、`text_overlap_suffix_prefix16`、`sanitize_clean_render`、`sanitize_clean_render_summary`、`sanitize_clean_block`、`sanitize_cap_cells`、`sanitize_command_report`、`sanitize_highlighted_snippet`、`sanitize_clip_highlighted_snippet`、`result_ptr`
- UTF-8入力: `sanitize_*`、`preview_indented_utf8`、`activity_shorten`、`activity_cut_to_width`、`activity_estimate_tokens`、`claude_parse_hand_back`、`jobs_output_tail_lines`、`jobs_kernel_output`、`activity_output_tail_lines`、`activity_file_tail_lines`、`slice_lines_utf8`は、TSブリッジが`isWellFormed()`済みの文字列を`Buffer.from(text,'utf8')`で渡し、Rust側はリリース時の全体UTF-8検証を省く（デバッグ時は`debug_assert!`）。`preview_indented_utf16`、`slice_lines_utf16`、`claude_parse_hand_back_utf16`は`isWellFormed()`済み文字列を`Buffer.from(text,'utf16le')`で渡す
- 探索順: 環境変数`DSH_TUI_SESSION_WASM`、カレントディレクトリ配下の`rust/target/wasm32-unknown-unknown/release/dsh_tui_session.wasm`、モジュールの親ディレクトリ
- WASMが見つからない場合や`DSH_TUI_SESSION_RUST=0`の場合はTS実装を使う

セッションログのフレーム走査・JSONL解析・パック済み行展開・予算付き読み取り・digest、ClaudeトランスクリプトのJSONL解析とolderスライス、Codexロールアウトのturn/item投影、他エージェント移行履歴のパーサ、画像ヘッダ解析、Codex app-server RPCの行分割はTS実装を使う。trajectoryのfrom-scratch foldもTS実装を使う。RawTrajectory全体のJSON文字列化と結果の再パースが支配的で、合成イベントで1,000件がRust約3,801µs対TS約328µs、5,000件が約17,943µs対約873µs、17,000件が約65,674µs対約2,921µsだったため、Rustのfoldと`trajectory-rust.ts`を持たない。フレーム再同期は正常なチェーンをTSのまま処理し、失敗候補が連続する病的な窓だけRustの`zstd_resync_frames`へ委譲する。V8の`JSON.parse`と文字列処理が速く、WASMへ渡して再シリアライズすると転送コピーと二重解析が増えるため、JSONLを丸ごと扱う処理はRust化しない。セッションログの旧形式読取はフレームmagicの探索にネイティブ`Buffer.indexOf`を使い、JSONLは全行配列を生成せず`indexOf`で逐次解析する。4MBに1,024フレームを含む合成バッファのmagic探索は約14,650µsから約141µs、51,000バイト・500フレームでは約84.8µsから約60.8µsへ短縮する。20MB・50,000行のJSONLは行配列を保持せず旧`split`と同等の時間で処理する。 セッションプレビューとリプレイ準備では、`previewSession`は末尾6件に達するまでイベントを逆走査し、`prepareReplayEvents`は末尾のassistant/messageまで逆走査したうえで不要イベントが現れるまで配列を複製しない。20,000イベント（assistant/chunk 19,000件＋assistant/message 30件＋末尾chunk 1,000件）の`prepareReplayEvents`は約86.5µsから約46.7µsへ短縮する。セッションツリーの`coalesceReplayEvents`はレガシー`assistant/chunk`を含まない通常のイベント列で入力配列を複製せずそのまま返し、100,000イベントの合成列で約448.1µsから約374.5µsへ短縮する。 `buildSessionTree`はセッションごとのタイトル・turn範囲・エントリ抽出を1パスにまとめ、forkされていないセッションでは継承部分の`.filter`複製を省く。`extractEntries`は`textOf`の単一ブロック高速路とエントリ更新の直接代入で割り当てを減らす。30,000イベント（5,000ターン）の合成ログで、`extractEntries`が約4.94msから約4.02ms、`buildSessionTree`が約11.45msから約10.83msへ短縮する。 `extractEntries`はエントリを明示フィールドで直接構築し、レガシー`assistant/chunk`を含まない通常ログでは`seenSteps`・`tentatives`・`abortedTurns`を生成せず、`coalesceReplayEvents`の1パスでチャンク有無を判定する。`firstTextOf`は配列`find`を使わずループし、`preview`は128文字以下で整形不要なテキストの空白正規表現とtrimを省く。30,000イベント（5,000ターン、15,000エントリ）の合成ログで、`extractEntries`が約3.55msから約1.57ms（最小値）、`buildSessionTree`が約7.04msから約4.05ms（最小値）へ短縮し、中央値はそれぞれ約3.95msから約1.60ms、約10.26msから約5.77msへ短縮する。 `flattenTree`の`activeFirst`は子が1件以下または全件同じ順序なら配列を複製しない。`filterTree`は可視判定・最近可視祖先の解決・可視子リストの構築を1パスで行い、`visibleParent`と中間のMap・Set・配列を生成しない。15,000エントリの平坦化ツリーで、`filterTree`がdefault＋空検索で約4.22msから約1.87ms、all＋検索で約2.82msから約1.62ms、user-onlyで約2.41msから約1.14ms、no-toolsで約3.38msから約1.57msへ短縮する。 `nearestVisibleIndex`は対象IDが可視一覧に含まれる通常のカーソル移動では、可視配列を直接走査して返し、祖先探索用の2つのMapを生成しない。15,000行の可視ツリーでは約1.16msから約0.023ms（最小値）、中央値が約1.58msから約0.024msへ短縮する。 `sessionPreview`はturn開始位置をイベント数分の配列へ保存せず、tool callの開始位置とtool resultを`parentCallId`別の入れ子Mapで索引し、`hasEarlier`も前置き配列を複製せず走査する。20,000イベントに100個の`turn.start`を加えた20,100イベント（tool call/result約10,000件）の窓切り出しが約1,579.4µsから約491.1µsへ短縮する。合成データの実測では、パック済み平文ログ1,000行（20万イベント）の読取が約38ms、圧縮ログが約37ms、Claudeトランスクリプト（40,000行）の読取が約59ms、Codexロールアウト5,000ターンのプレビューが約44ms、Claude移行トランスクリプト（5.1MB）の解析が約25msで、Rust/WASM経由のJSON往復はこれらより遅い。 Codex RPCとClaude stderrの行分割は、`indexOf`で改行を逐次探し、部分文字列が空のときの連結と余分なスライスを省く。10,000行のJSON-RPC入力が約309.6µsから約298.6µs、5,000チャンクが約261.7µsから約231.5µs、1MBのCRLF入力が約4,437.5µsから約4,266.6µs、2,000チャンクのstderrが約80.8µsから約60.0µsへ短縮する。 Codex RPCクライアントは通知リスナーが1件のとき配列を複製せず直接呼び出し、0件なら走査しない。CodexHubはスレッドに直接sinkがある通知でSetを確保せず、バッファのない既知スレッドへ通知用オブジェクトを生成せず配送する。偽トランスポートで10万通知を流す処理が3回の中央値で約55.4msから約50.3msへ短縮する。 trajectoryの増分fold `createAgentTrajectorySource`は、durable seqの重複判定を種別ごとの数値Setで行い、イベントごとに`type#seq`文字列を生成しない。100,000件のseq付き`assistant.delta`が約23.0msから約13.5msへ短縮する。 レガシーセッションログの探索`findSessionLogFile`は、ルートとセッション世代ディレクトリを`readdirSync`する前に`existsSync`で存在確認する。存在しないルートへの5,000回探索が約56.8msから約23.3msへ短縮する。

セッション一覧の`listSummaries`は、走査中に各レコードのサマリーを1回だけ生成し、部分通知ではその配列を複製してソートする。部分通知は最初の32件とワークスペース完了境界に加え、64・128・256・512件と段階的に間隔を広げ、512件以降は512件ごとに通知する。イベントループへのyieldは従来どおり32件ごとに行う。5,000セッションの合成一覧を部分通知付きで取得する処理が約110msから約64msへ短縮し、部分通知でUIへ渡す行数が約391,872件から約23,520件へ減る。

CLI探索は、存在しないPATHディレクトリやホーム配下のnvm・fnm・mise・`.npmrc`を調べるときに例外を生成しないよう、`readDirCached`・ファイル判定・semverディレクトリ走査・`.npmrc`/nvm alias読取で`statSync(..., {throwIfNoEntry:false})`と`existsSync`を使う。欠損PATH22件を含む探索1,000回が約129.4msから約61.7msへ、欠損ホーム構成での`getUserBinDirs`1,000回が約54.5msから約29.6msへ短縮する。 `readPackageVersion`は親`package.json`とVoltaメタデータを読む前に`existsSync`で存在確認し、`/usr/bin/ls`のようなネイティブバイナリでの1,000回探索が約33.8msから約14.7msへ短縮する。

チャネル投影の思考行デバッグログは、`apply`バッチと`settleStreaming`の開始時に`DSH_TUI_DEBUG`の有効性を一度だけ確認し、無効時はログ文字列の生成と`logForDebugging`呼び出しを行わない。45,000イベント・5,000ターンの合成履歴再生で、`projectHistorySlice`が約26.0msから約23.7msへ短縮する。 投影器のメッセージ処理では、`textOfBlocks`を単一テキストブロックの高速路とループ結合にし、assistantのreasoning結合も配列のmap/joinを避ける。選択添付の復元は`<attached-file path="`で始まるブロックだけ正規表現を実行する。256文字以上のASCIIテキストのトークン推定は正規表現1回で早期returnし、`estimateTokensFractionJs`へ二重走査しない。20文字以下のASCII判定は正規表現ではなく文字コード走査で行う。同じ45,000イベントの合成履歴再生で、`projectHistorySlice`が約23.2msから約20.8msへ短縮する。 チャネル投影は行と行配列を同じリビジョンで一度にダーティ記録し、行配列は非列挙シンボルプロパティ（配列ごとに1回だけ定義し、以後は直接代入）、行オブジェクトはWeakMapへ書く。読み取りビューはオブジェクト同一性とリビジョンで未変更行を再利用する。assistantメッセージは本文・reasoning・コンテキスト推定を1回のブロック走査で集め、内部ターン終了では`DSH_TUI_DEBUG`を再読込しない。短いプレビューは整形が不要な128文字以下のテキストで空白正規表現とtrimを省く。assistantのステップ行索引は`turn`と`step`の数値キーによる2段Mapで持ち、文字列キーの生成とハッシュ参照を行わない。非数値で始まるアンカーでは`String(seq)`変換を省く。`turnFailedAttempts`のクリアは非空時だけ行う。45,000イベント・5,000ターンの合成履歴再生で`projectHistorySlice`が約18.7msから約9.9ms（最小値）、中央値が約23.9msから約13.6msへ短縮する。 レガシー（seq付き）assistant.deltaの重複・累積・重なり判定は、行全体の文字列ロープに対して`endsWith`せず、行ごとにフラットな末尾をキャッシュして判定する。通常は直近64コード単位に保ち、より広い重なりが必要になった行だけ128→256→…→4,096コード単位へ倍々で拡張する。行ごとの状態は1つのMapで管理し、累積prefixの比較は先頭スライス比較を使い、重なり探索は部分文字列スライスを作らず末尾キャッシュとdeltaのコード単位を直接比較する。推論行のテキスト置換時は末尾キャッシュを破棄する。10万件の重複しない短いdeltaの履歴再生が約3,305msから約30.7msへ短縮する。

検索スニペットの一括クリップは、304文字の合成入力で1,000回あたり約59.7msから約20.6msへ短縮する。TS側でgraphemeごとのスパン配列とオブジェクトを作らず、Rust内で幅計算とセグメント結合まで完結させる。

切り詰めの安全経路は、640コード単位の入力1,000回あたりで、`truncateMiddle`がASCII約44.2msから約3.7ms、日本語約114.3msから約3.9msへ短縮する。`truncateWidth`はASCII約5.7msから約2.7ms、日本語約24.5msから約2.8ms、`tailWidth`はASCII約7.2msから約2.8ms、日本語約27.2msから約2.9msへ短縮する。

折返しの安全経路は、1,024コード単位の入力1,000回あたりで、`wrapWidth`がASCII約15.5msから約9.9ms、日本語約49.1msから約8.9msへ短縮する。

`wrapPathWidth`は512コード単位のパス1,000回あたりで、ASCII約37.3msから約4.6ms、日本語約65.2msから約4.3msへ短縮する。

相対パスの省略切り詰めは、深い日本語パス（20階層＋ファイル名）で`compactWorkingDirectory`がRust約3.9µs/call、TS約9.4µs/call、深いASCIIパス（25階層）でRust約4.8µs/call、TS約5.4µs/callだった。

ジョブ出力のRust化は、末尾から必要行だけを逆走査し、行ごとの文字列配列を作らずに保持行だけを文字列化する。TS実装との比較では、`onOutputSeen`の50KB（1,000行）が約54.9µsから約10.3µs、250KB（5,000行）が約279.8µsから約92.1µs、1MB（20,000行）が約1,128µsから約87.1µs、疎なCRLF 1MBが約13,851µsから約94.8µs、ステータス行1MBが約5,488µsから約1,167µs、空白行1MBが約14,174µsから約2,194µsへ短縮する。`onKernelOutput`では通常行の1MBが約635.5µsから約87.5µs、疎なCRLF 1MBが約9,500µsから約98.4µs、ステータス行1MBが約3,936µsから約149µs、空白行1MBが約9,338µsから約2,139µsへ短縮する。単一行の巨大入力はTS高速路を使う。

非ASCIIの大きなジョブ出力はUTF-16LE版を使い、最小値でCJK 480,000文字の`job_output`末尾・カーネル出力がTS約999.7/627.8µsからRust約392.7/379.5µs、絵文字325,000文字が約1518.2/965.6µsから約116.2/119.2µs、ASCII 465,000文字が約791.8/437.6µsから約54.0/52.9µs、CJKステータス行220,000文字が約605.1/352.7µsから約56.8/50.5µsへ短縮する。UTF-16LE版の改行・単独CR探索を`memchr`/`memrchr`にしたことで、CJK 5,000文字×20行（100,120文字）の直接計測は`jobsOutputTailLinesRust`が約84.8µsから約69.9µs、`jobsKernelOutputRust`が約82.5µsから約67.7µsへ短縮する。

activity行正規化は末尾から必要行だけを逆走査し、行ごとの文字列配列を作らない。TS実装との比較では、イベント出力末尾は10KBが約8.29µsから約5.72µs、100KBが約75.02µsから約16.16µs、1MBが約832.4µsから約145.7µs、CRLF 100KBが約76.35µsから約14.39µs、進捗CR 100KBが約109.9µsから約13.17µs、空白行1MBが約11,172µsから約2,479µsへ短縮する。ファイル末尾は10KBが約22.23µsから約4.88µs、100KBが約219.7µsから約13.01µs、1MBが約2,271µsから約124.2µs、CRLF 100KBが約220.9µsから約13.41µs、進捗CR 100KBが約503.4µsから約12.13µs、空白行1MBが約30,182µsから約2,763µsへ短縮する。8,192文字未満のイベント出力と2,048文字未満のファイル末尾はTS実装を使う。subagent確定行は約109万文字の通常行でTS約373.3µsからRust約123.8µs、空行・空白行主体200,000文字で約974.6µsから約23.5µsへ短縮し、64KB未満や先頭4,096文字の改行が少ない長行中心の入力はTS経路を使う。

非ASCIIの大きな出力はUTF-16LE版を使い、最小値でCJK 480,000文字のイベント出力末尾・ファイル末尾・subagent確定行がTS約741.9/1552.7/355.8µsからRust約385.2/377.7/181.8µs、絵文字325,000文字が約1174.5/2234.3/559.4µsから約109.0/122.6/135.0µs、ASCII 465,000文字が約606.0/1305.2/198.3µsから約51.0/51.6/83.2µsへ短縮する。UTF-16LE版の走査では、CJK 5,000文字×20行（100,120文字）の直接計測で`activityOutputTailLinesRust`が約83.0µsから約66.3µs、`activityCommitLinesRust`が約75.6µsから約49.9µs、`activityStreamSplitRust`が約116.3µsから約74.0µsへ短縮する。


activityのストリーミング追記は、大きな複数行チャンクを一括反映し、高密度の行入力だけRustで末尾160行を切り出す。旧TSの逐次pushLine実装との比較では、8KB（160行）が約386.3µsから約58〜72µs、560KB（10,000行）が約11,556.8µsから約0.33〜0.35ms、2.8MB（50,000行）が約66,031.7µsから約0.82〜1.39ms、1MBの改行なしが約364.9µsから約16µs、10,000行（108KB、平均行長約11）が約13,360.5µsからRust約150µs（TS一括約350µs）へ短縮する。100,000空行（100KB）はTS一括約928µsからRust約128µs、200,000行（400KB）が約2,169µsから約398µsへ短縮する。高密度の非ASCII入力はUTF-16LE版を使い、公開activity projectionの最小値でCJK 70,000文字がTS約246.3µsからRust約140.8µs、絵文字60,000文字が約255.3µsから約148.9µsへ短縮する。 公開`createActivityProjection`のサブエージェントツールはID→呼び出しのMapを挿入順で保持し、追加・更新・参照と上限200件の退避を配列の線形探索や`splice`移動なしで行う。表示用の`toolCalls`配列は変更後に公開するときだけMapから生成する。200ツール保持時に20,000回の`tool.call`＋`tool.result`を交互に処理するケースが約69.7msから約44.9msへ、20,000回の`tool.call`追加が約49.4msから約47.2msへ短縮し、20,000回の`tool.result`更新は約14.6〜15.0msで同等だった。 `createActivityProjection`のサブエージェント`assistant.delta`追記では、`outputEvents`と`output`を増分更新し、deltaごとに全行配列を`map`し直さない。単一行へ10,000チャンクを追記するケースが約14.9msから約11.3ms、100行・200,000文字を10,000チャンクで追記するケースが約21.8msから約15.0ms、5,000行を各チャンクで追記するケースが約33.2msから約18.1msへ短縮する。 サブエージェントのスナップショットは、公開後に出力行とツール呼び出しを書き換えず、変更時は新しいオブジェクトへ差し替える。`copyOf`と`subagentView`は配列だけを浅く複製するため、deltaごとに全行・全ツールを複製しない。160行を保持した状態で10,000回のdeltaを適用する処理が単一行で約33.9msから約13.9ms、複数行で約43.8msから約22.8msへ短縮する。200ツールを保持した状態で10,000回のdeltaを適用する処理は約70.5msから約5.8msへ短縮する。旧スナップショットは後続のdelta・ツール結果・終了で変化しない。 一覧公開は、通常更新時に全サブエージェントをMap反復して複製し直さず、公開配列の変更位置だけを差し替える。構成変更時のみ全件を再構築し、ツール呼び出し配列はツール操作時だけ新しい配列へ差し替える。100サブエージェント保持時にツール200件の1件へ10,000回のdeltaを適用する処理が約11.5msから約3.0msへ短縮し、旧スナップショットは後続のdelta・ツール結果・終了で変化しない。 背景ジョブ一覧も通常更新時に全ジョブをMap反復して複製し直さず、公開配列の変更位置だけを差し替える。ジョブの出力配列は変更時に新しい配列へ差し替えてスナップショットと共有し、単一行の出力は正規表現分割を通さず、末尾30行は既存配列と新規行を二重に複製せず切り出す。40ジョブ保持・各30出力行で、10,000回の進捗更新が約12.9msから約3.2ms、10,000回の出力追記が約15.8msから約4.6msへ短縮する。

トークン推定のUTF-16経路は、CJK混在の1,024文字でTS約3.10µsからRust約2.20µs、4,096文字で約12.19µsから約7.79µs、16,384文字で約49.11µsから約21.69µs、英数字混在の1,024文字で約1.96µsから約1.04µs、4,096文字で約7.67µsから約3.51µs、絵文字混在の1,024文字で約3.79µsから約2.02µs、4,096文字で約14.57µsから約7.50µsへ短縮する。

サニタイズは、128文字・セル上限120の`cleanRenderText`がTS約26.5µsからRust約5.1µs、`capCells`がTS約26.4µsからRust約3.2µs、256文字・セル上限240が約89.5µsから約6.7µs、約92.1µsから約4.9µs、1024文字・セル上限240が約101.9µsから約11.4µs、約103.0µsから約6.8µs、40,000文字・セル上限4,000が約20,773µsから約320µs、約22,530µsから約157µsへ短縮する。CJK混在では192文字・セル上限240が約184.5µsから約8.7µs、約181.8µsから約7.4µs、40,000文字・セル上限4,000が約10,321µsから約478µs、約10,229µsから約306µsへ短縮する。`cleanBlockLines`は2,048文字で約39.0µsから約27.3µs、8,192文字で約169.5µsから約97.6µs、32,768文字で約627.4µsから約401.1µsへ短縮する。非TUIブリッジの入力エンコードを`Buffer.from`へ変更し、Rust側の全体UTF-8検証を省いた大入力では、270,000文字ASCIIの`cleanRenderText`が約210.1µsから約203.0µs、126,000文字CJKが約565.8µsから約159.6µsへ、`cleanRenderSummary`はASCIIが約122.9µsから約104.9µs、CJKが約452.3µsから約62.0µsへ、`capCells`はCJKが約1,175µsから約744µs、高速文字の単一パス化とUTF-8バイト走査で、ASCII 120,000文字がTS約294.8µsからRust約92.2µs、CJK 100,000文字がTS約723.9µsからRust約486.1µs、かな・漢字60,000文字がTS約563.9µsからRust約285.5µs、ASCII/CJK混在84,000文字が従来Rust約291µsから約234.5µs（TS約211.6µs）へ短縮し、`cleanCommandReport`はASCIIが約72.9µsから約53.7µs、CJKが約568.6µsから約366.0µs、`cleanBlockLines`は46,000文字CJKで約1,060µsから約907µsへ短縮する。

絵文字・結合文字を含む大入力でも、幅が上限を超えた時点で残りを走査しない。絵文字混在120,000文字で`cleanRenderText`がTS約4,862µsからRust約168µs、`cleanRenderSummary`が約9,449µsから約260µs、ASCII/CJK/絵文字混在121,500文字が約2,200µs/約4,178µsから約130µs/約129µs、CJK 100,000文字が約918µs/約1,832µsから約130µs/約128µs、絵文字100,000文字が約2,393µs/約4,569µsから約197µs/約196µsへ短縮する。

プレビューは、`preview`が上限確定と省略記号付与までRustで行う。1,024文字の散文でTS約6.20µsからRust約1.75µs、4,096文字で約23.39µsから約2.18µs、16,384文字で約105.61µsから約6.24µs、複数行4,096文字で約27.67µsから約1.79µs、CJK 1,024文字で約4.61µsから約1.61µs、16,384文字で約64.34µsから約4.62µsへ短縮する。`previewIndented`はASCII散文1,024文字でTS約1.90µsからRust約1.61µs、2,048文字で約3.29µsから約2.43µs、4,096文字で約6.41µsから約4.13µs、複数行1,024文字で約2.81µsから約2.23µs、2,048文字で約5.17µsから約3.69µs、4,096文字で約9.98µsから約6.60µsへ短縮する。非ASCIIの大きな行は`preview_indented_utf16`を使い、CJK 3,840文字でTS約7.97µsからRust約3.16µs、15,360文字で約30.72µsから約10.53µs、70,000文字で約139.49µsから約45.15µs、絵文字4,000文字で約8.35µsから約3.27µs、CRLF混在4,200文字で約18.41µsから約8.06µsへ短縮する。適用下限は512文字で、512文字の散文はTS約3.02µsからRust約1.67µs、複数行は約3.01µsから約1.64µs、CJKは約1.97µsから約1.77µsへ短縮する。CJK混在では1,024文字が約4.17µsから約4.09µs、2,048文字が約6.41µsから約2.44µs、4,096文字が約12.75µsから約2.84µs、16,384文字が約47.53µsから約7.87µsへ短縮する。trajectoryの`previewText`は200KBの入力で、散文のlimit 120がTS約2.91µsからRust約1.92µs、limit 200が約4.72µsから約1.65µs、limit 400が約9.04µsから約2.67µs、CJK混在のlimit 200が約2.61µsから約1.56µs、limit 400が約5.07µsから約2.68µsへ短縮する。`previewFlatFast`により、空白を含むASCII 1,000,000文字が約604µsから約1.16µs、空白なしASCII 1,000,000文字が約42.3µsから約1.12µs、CJK 300,000文字が約67.7µsから約1.17µs、空白を含むCJK 240,000文字が約52.4µsから約1.15µs、CRLF混在800,000文字が約182.4µsから約1.25µsへ短縮する。空白だけの1,000,000文字は連続空白が4,096単位を超えるため従来経路へフォールバックし、約1.77msで処理する。 `previewIndented`の早期終了高速路は、4,096文字ASCIIが約6.7µsから約1.7µs、1,900,000文字ASCIIが約2,735.6µsから約1.8µs、CJK 360,000文字が約387.5µsから約4.7µs、絵文字233,338文字が約159.0µsから約4.4µs、CRLF混在CJK 210,000文字が約358.5µsから約5.3µsへ短縮する。 `copyPreview`は表示文字列の短いスライスが元の長い文字列を保持しないよう、1文字のASCII接頭辞を付けて切り戻すコピーを使う。`preview`の短い入力100,000回が約47.8msから約23.8ms、短いスライス入力が約49.8msから約33.3msへ短縮し、64件の短いプレビューを保持した後のヒープ増加は約13〜15KBに収まる。45,000イベント・5,000ターンの履歴再生で`projectHistorySlice`が約21.6msから約19.2msへ短縮する。

コマンドレポートは、200行×4,000文字（800,000文字入力、64Kコード単位へ切り詰め）でTS約180µsからRust約74µs、64K文字のANSI/制御文字混在出力で約131〜145µsから約38µs、CJK 64K文字で約735〜850µsから約590〜625µs、4,096文字の散文で約19.2µsから約17.3µs、CJK 2,048文字で約66.8µsから約36.7µsへ短縮する。罫線文字の4,096文字出力はTS約131µsからRust約55µsへ短縮する。2,048文字未満のASCIIと256文字未満の入力はTS経路を維持する。

メッセージ監視の要約は、262,144文字の散文で従来の2回整形（Rust有効）約1,847µsから約125µs、ANSI混在で約1,464µsから約121µs、制御文字混在で約1,466µsから約47µs、CJK混在で約4,495µsから約862µsへ短縮する。65,536文字では散文約456µsから約25µs、CJK約1,114µsから約193µs、16,384文字のCJKで約287µsから約54µsへ短縮する。TSフォールバックでも従来と同じ2回整形の出力を返す。検証後の封筒は1回だけ凍結して全購読者で同じfreeze済みオブジェクトを共有し、5購読者へ262,144文字を配信する中央値は約914.6µsから約318.5µsへ短縮する。同期リスナーが即座に完了する場合は`runWithBudget`がタイマーとPromiseチェーンを作らず、5購読者への配信は交互計測の最小値で20文字が約220.9µsから約211.3µs、1,000文字が約228.8µsから約218.5µs、100,000文字が約238.2µsから約230.9µsへ短縮する。Promiseを返すリスナーは従来どおり1,500msのタイムアウト対象になり、未解決なら購読を閉じる。

モード・権限foldはplan/mode・sandbox/mode・approval/policy・permission/presetを1パスで集計し、スナップショット配列の長さ・先頭・末尾参照でキャッシュを検証する。200,000イベント・8モードで、モードごとに3種のfoldを呼び直していた反復走査は約3,538µs、キャッシュなしの1走査は約686µs、同一スナップショットのキャッシュ後は約0.2µsで解決する。

Codexコマンド表示の`commandTitle`は`split('\n')`をやめて`indexOf`と`slice`で先頭行だけを切り出し、50,000行1,150,000文字のコマンドで約627.7µsから約0.2µsへ短縮する。`unwrapShell`は先頭トークンがPOSIXシェルまたはPowerShellラッパー候補でない場合に正規表現を実行せず、1,000,000文字の空白なしコマンドで約2,174µsから約41.3µsへ短縮する。`unquote`は単一引用符内にアポストロフィとNULがなければそのまま返し、二重引用符内にバックスラッシュがなければ引用符の有無だけを確認する。PowerShellの引用1,120,035文字コマンドで約968µsから約516µsへ短縮する。 `classifyCommand`は`flatMap`・`Set`・`map`を作らず1回のループでアクションを分類する。`toolCallOf`はシェルラッパー展開したコマンドを`commandShape`と`argsJson`で共有し、`toolResultOf`はread成功時以外はコマンド展開とタイトル生成を行わない。`toolCallOf`＋`toolResultOf`の計測で、通常コマンドが約4.9µsから約3.7µs、100,000文字のコマンドが約25.8µsから約15.2µs、100,000文字のシェルラッパーが約105.6µsから約55.4µs、100アクションのreadコマンドが約96.1µsから約88.1µsへ短縮する。

Codexの背景タスク出力は、端末ごとに末尾64KiBをチャンク列で保持し、小さいdeltaのたびに全tailをUTF-8へ変換しない。上限超過時は先頭から捨てるUTF-8バイト数ぶんだけ文字単位で進んでスライスし、チャンクが512本を超えたら結合する。`aggregatedOutput`の設定とタスク読み出しは従来と同じtailを返し、孤立サロゲートの置換とサロゲートペア分割時のUTF-8バイト数も維持する。100msで`task.output`へまとめるpendingも同じ方式で保持する。`createCodexTasks`の`commandOutputDelta`計測で、空からASCII 10文字deltaを10,000回が約61,281µsから約879.6µs、ASCII 50,000文字から10文字deltaを10,000回が約117,483µsから約1,099.4µs、CJK 20,000文字から5文字deltaを5,000回が約149,510µsから約780.5µsへ短縮する。 64KiBを超える単一deltaは既存チャンクへ積まず、UTF-8バッファから末尾64KiBを切り出してフラットな文字列へデコードする。1MB deltaを5回通知した処理がASCII約15.7msから約1.7ms、CJK約27.4msから約4.7ms、改行だけの入力が約9.6msから約2.0msへ短縮し、8MB入力後の保持ヒープが約7.8MBから約70KiBへ短縮する。 chunk列は先頭オフセットで管理し、切り詰め時に`splice(0,index)`で残り全chunkを移動しない。孤立サロゲートの有無は`isWellFormed()`で判定し、不正時だけ走査する。64KiBを超える入力は`Buffer.from`を1回だけ呼んで末尾を切り出し、trimの文字幅判定はASCII・2バイト文字を先に分岐する。100文字CJK deltaを100,000回追記する処理が約110.2msから約23.0ms、20文字CJKが約24.2msから約21.1msへ短縮する。 `commandOutputDelta`は端末のitemIdから端末を引くMapを併設し、deltaごとに端末一覧を配列展開して線形探索しない。128端末保持時に空deltaを100,000回通知する処理が3回の中央値で約58.4msから約1.12msへ短縮する。重複itemIdでは最初に一致する端末を引く順序を保ち、itemId更新・退避・resetで索引も更新・解除する。

Codexのネイティブ履歴保持は、ターンのメモリ上限判定に`JSON.stringify`で全体を文字列化せず、文字列長とキー・配列の構造分だけを再帰的に数える。項目完了は既存ターンの重みに追加または更新した項目の差分だけを加算し、古いページの追加は保持済みターンの重みを再利用する。`createCodexTranscriptHistory`計測で、20,000文字の項目を200件追加する`itemCompleted`が約196.6msから約0.41ms、400件が約872.6msから約1.22ms、10,000文字×5項目のターン800件の初期化が約16.0msから約9.91msへ短縮する。600ターン保持時の20ターン追加ページは約0.17msで処理する。

エージェントビューの履歴foldは、同じバッチ内の`user/message`・`assistant/message`・`tool/call`・`session/title`を走査した後、最終的に残る要約とタイトルだけを`oneLine`で整形する。最初のプロンプトと要約が同じ本文のときは整形結果を共有する。`foldAgentViewEvents`計測で、100,000文字のassistantメッセージ200件を含む履歴の初期foldが約92.7msから約0.52msへ短縮する。 エージェントビューが参照する管理セッション台帳`readAgentViewSessions`は、ファイルのdev/ino/size/mtime/ctimeをstampとしてキャッシュし、変更がなければ同期`readFileSync`とJSON解析を繰り返さない。10,000回の連続読み取りが約3.84µs/callから約1.50µs/callへ短縮する。

バックエンドのチャンク行分割は、行ごとに残り文字列を切り直さず、チャンク内の開始位置を進めて改行を探し、改行後の末尾だけを次のチャンクへ持ち越す。子プロセスstderrの`drainLines`計測で、940,000文字・20,000行を1チャンクで渡す処理が約387.1µsから約282.3µs、4,096バイト×230チャンクが約492.6µsから約350.7µsへ短縮する。ACP RPCの行分割は10,000行を1チャンクで渡す処理が約189.8µsから約184.9µs、4,096バイトチャンクが約250.5µsから約242.2µsへ短縮する。サブエージェント状態の単体取得`SubagentActivityStore.get`は、全状態の`snapshot`を作って検索せず対象1件だけを複製する。100サブエージェント（各160行・20ツール）保持時の`get`が約42.6µsから約0.4µsへ短縮する。 ACP翻訳器のツール更新は、累積contentの成長判定で`startsWith`による接頭比較の代わりに長さ確認と先頭スライス比較を使い、`toolContentText`は単一ブロックの高速路と単一ループ結合で中間配列を作らない。JSONパース由来の累積文字列を1,000回更新（200文字ずつ増加、最終200,000文字）する処理が約46.0msから約5.7ms、1,000文字ずつ増加して最終2,000,000文字の2,000回更新が約876msから約25.5msへ短縮する。 ツール終端は`terminalTools`集合で管理し、`agent_message_chunk`/`agent_thought_chunk`は終端ツールがあるときだけ`settleFinished`を呼び、開いているattemptがあれば`ensureAttempt`の空配列生成を省く。100,000回のメッセージチャンク処理がツール0件で約20.2msから約14.1ms、200件保持で約126.1msから約13.9msへ短縮する。 `tool_call_update`のフィールドマージは`Object.entries`・`filter`・`Object.fromEntries`をやめ、null/undefined以外の列挙プロパティを直接コピーする。20,000回の`tool_call_update`が単一ツールで約16.0msから約5.3ms、100ツール保持で約17.7msから約8.5msへ短縮する。

移行パーサのツール結果切り詰め`clampToolText`は、上限超過時に全文を`Buffer.from`で複製せず、総UTF-8バイト数だけを`Buffer.byteLength`で測り、先頭65,536コード単位以内だけをエンコードして文字境界を戻す。10,000,000文字のASCII入力が約1,517µsから約138.8µs、CJK 10,000,002文字が約3,309µsから約509.7µs、500,000絵文字が約591.3µsから約137.0µsへ短縮する。OMP移行パーサは`raw.split('\n')`で全行配列を作らず、`indexOf`で改行を逐次探して行ごとにJSONを解析する。16,155,559文字・100,000行の合成入力の走査が約68.8msから約65.7msへ短縮する。

移行パーサのタイトル正規化`normalizeTitle`は、先頭の非空白をネイティブ検索で探し、平坦化した結果を最大80コードポイントまでしか構築しない。80コードポイントを超えると検出した時点で残りを走査せず、79コードポイント目までの位置を記録して末尾空白を除き省略記号を付ける。32コード単位以上の空白列はネイティブ検索で飛ばす。100,000文字の空白区切りプロンプトが約870.6µsから約4.4µs、1,000,000文字が約15,885.6µsから約1.2µs、CJK 100,000文字が約1,777.9µsから約1.5µsへ短縮する。短いタイトルは約0.3〜0.4µsで同等。20,009ケースのランダム・境界入力（サロゲート・孤立サロゲート・全JS空白・80/81コードポイント境界）で旧実装と出力差分0。

エージェントビューの`oneLine`は、524,288文字以上で先頭・1/3・2/3・末尾の各4,096コード単位に768個以上のJS空白がある高密度入力を、既存の`preview_flat_prefix_utf16`を上限なしで使う`foldWhitespaceRust`へ渡してUTF-16LEのまま空白を畳む。1,000,000文字の空白区切りASCIIが約11,375.4µsから約4,741.2µs、CJK 800,000文字の空白区切りが約13,171.8µsから約4,048.0µs、改行区切り1,000,000文字が約11,651.2µsから約4,448.0µsへ短縮する。疎な1,000,000文字は正規表現経路のまま約107µs、空白なしASCIIは約54.3µs、空白なしCJKは約1,093.9µs。

移行パーサのJSONL入力は、`scanJsonl`で1レコードずつコールバックへ渡し、全レコードを保持する`records`配列を作らない。`parseJsonl`と同じ行分割・CRLF・空行・不正JSONの扱いを保ち、Codexロールアウト、Claude Codeトランスクリプト、Grok Build履歴の移行解析が使う。21,788,890文字・100,000行の合成JSONLで、全件を保持する計測が約98.0ms・最大常駐メモリ約234MB、`scanJsonl`の逐次処理が約88.8ms・最大常駐メモリ約190MBだった。 `parseJsonl`と`scanJsonl`は行頭が`{`なら`trim`による空行判定を省く（JSONオブジェクト行は空行になり得ない）。10,000行の合成JSONLで`parseJsonl`が約8.28msから約8.13ms（最小値）、中央値が約9.17msから約8.69msへ短縮する。

Codexロールアウトプレビューは`scanJsonl`で1行ずつメタ確認とターン構築を行い、全レコード配列を保持しない。`createTurnsBuilder`の`push`で行を検証・反映し、`finish`で末尾の整合性検査を行う。アンカー管理`rememberAnchor`は、`anchorTurns`Mapの上限4,000件を保つ際に最古キーを`keys().next()`で取得せず、必要時に伸長する挿入順リング配列から退避キーを直接得る。20,000件の登録・退避が約18.7msから約2.5msへ短縮する。19,493,677文字・20,000ターン（各ターンにuser/agentメッセージ1件）の合成レガシーロールアウトで、`codexRolloutPreview`が約248.6msから約190.6ms、最大常駐メモリが約233MBから約212MBへ短縮する。 ターン内のitem更新も、ターンごとのID→配列位置Mapで対象を引き、started/completedの更新をO(1)にする。1ターンに5,000 itemをstarted/completedするpaginatedロールアウト（10,000件のitemイベント）のプレビューが約105msから約31ms（3回の中央値）へ短縮する。 Codex/Claudeの検証ヘルパー`arr`は非配列に共有の凍結空配列を返し、呼び出しごとの空配列生成をなくす。Codexの`itemEvents`は出力先配列を受け取れるようにし、`replayTurns`とライブ通知がイベント配列を再利用する。ロールアウトプレビューのレガシー`user_message`も画像・ローカル画像の空配列に`map`を作らず直接`push`する。20,000ターン・80,001行（20,213,675文字）の合成レガシーロールアウトで、`codexRolloutPreview`の処理時間が約127msから約120msへ短縮する。 Codexの`itemEvents`はユーザーメッセージのテキスト・ブロック・画像を1パスで抽出し、アシスタント試行の`summarized`集合を必要時だけ生成する。テキストのみのユーザーメッセージ100,000件で、別走査の`transcriptImages`が約1.64ms、試行ごとの未使用な2集合生成が約3.04ms相当を削減する。`parseQuestionReply`は通常の非空白先頭文字を早期拒否し、200,000件で約1.47msから約1.17msへ短縮する。 Codexの`itemEvents`は`turn.start`・`assistant.attempt.start`・`assistant.message`・`turn.end`・`usage`・`user.message`・`tool.call`・`tool.result`を条件付きスプレッドではなく明示フィールドと条件付き代入で構築する。`replayTurns`は`userMessage`・`hookPrompt`・`subAgentActivity`・`enteredReviewMode`の完了フェーズと`exitedReviewMode`の開始フェーズを呼ばない。20,000ターンの合成レガシーロールアウトで`codexRolloutPreview`が約111.5msから約98.8ms（最小値）、中央値が約124.1msから約111.4msへ短縮する。 Codexライブ翻訳のdeltaは、通知先頭で取得した時刻を`deltaTo`へ渡して重複した`ctx.now()`呼び出しを省く。10万件の`agentMessageDelta`通知で約12.1msから約11.7ms（最小値）へ短縮する。 プレビュー専用の`ItemContext`は`trackAnchors:false`で、イベント生成だけを行う`codexRolloutPreview`ではユーザーメッセージのアンカー索引（`anchorTurns`・リング配列）へ登録しない。20,000ターン・80,001行の合成レガシーロールアウトの同一プロセス交互計測で、`codexRolloutPreview`が約158.1msから約130.1ms（最小値）、中央値が約176.2msから約148.2ms、平均が約177.7msから約149.0msへ短縮する。 非圧縮ロールアウトの本文読込は、`stat`で64MiB上限を確認してから`readFile`で一括取得し、圧縮ファイルと先頭行取得は従来のストリームを使う。20,000ターン・80,001行の合成レガシーロールアウトの同一プロセス交互計測で、`codexRolloutPreview`が約106.7msから約103.0ms（最小値）、中央値が約120.9msから約116.3ms、平均が約118.9msから約115.7msへ短縮する。

Codexトランスクリプト履歴は、保持ターンのIDから配列位置を引くMapを維持し、ライブのturn/item通知で`loaded.find`による線形走査を行わない。上限超過時は先頭から`shift`せず読み出し開始位置を進めて古いターンの索引だけを消し、512件ごとに配列を詰めて索引を再構築する。古いページの追加時は索引を再構築する。1,000ターン保持時に既存ターンへ10,000回のitem完了通知を送る処理が約86.7msから約9.7ms（3回の中央値）へ、完了ターンを10,000件追加する処理が約209.6msから約21.4msへ短縮する。 Codexセッションのturn記録`seenTurns`は上限64件超過時に配列展開とfindを使わず、Map反復子で現在ターン以外の最古キーを削除する。20,000ターンの記録・退避が約5.15msから約2.56msへ短縮する。 同一ターン内のitem更新は、ターンごとのitem ID→配列位置Mapと配列のin-place更新で行い、更新ごとの配列複製と`findIndex`を省く。1,000 itemを持つターンへ10,000回のitem完了通知を送る処理が約72.5msから約10.9ms（3回の中央値）へ短縮する。

Claudeトランスクリプトプレビューは、コンパクションで表示対象外になった履歴（`omitted`）の`hasEarlier`判定に早期終了プローブを使う。`claudeTranscriptHasConversation`はリプレイ中に会話イベント（人間発言・確定assistantメッセージ・tool call/result）を検出した時点で走査を止める。あわせて`visibleChain`は親が既存メッセージを指す通常リンクでSetと配列を確保せず直接処理し、葉の一意性は配列filterを作らず走査し、表示済みUUID集合と`omitted`を中間配列なしで構築する。巨大ファイルの空判定は`trim`せず非空白文字の有無で行う。10,000メッセージ・5,000ターン相当の合成Claudeトランスクリプトで、終盤にコンパクション境界を置いた場合の`previewClaudeSession`が約67.3msから約15.6ms（3回の中央値）、最大常駐メモリが約122MBから約107MBへ短縮する。 さらに`visibleChain`は分岐のない直線チェーンでは1パス目の走査で親子関係と挿入順を確認し、分岐・橋渡し・循環の索引Mapと`messages` Map、`olderSlice`の再走査を作らず、mainメッセージ配列をそのまま返す。`uniqueTranscript`と`locateClaudeTranscript`の`statSync`は`throwIfNoEntry:false`を使い、存在しないファイルのENOENT例外を避ける。10,000メッセージ・5,000ターン相当の合成Claudeトランスクリプトで`previewClaudeSession`が約16.3msから約15.1ms（最小値）へ短縮し、存在しないファイルのstatが約4.89µs/callから約1.38µs/callへ短縮する。 各メッセージ本文100文字のuser/assistant 5,000ターン（10,000メッセージ）の直線チェーンでは、`previewClaudeSession`が約28.6msから約25.0ms（最小値）、中央値が約35.0msから約28msへ短縮する。

Claude翻訳器は、ターン・ステップ・試行・モデル・使用量・ツール結果数などの共有状態と依存関係を、getter/setterではなく1つのプレーンオブジェクトで保持する。`attempts`・`messages`・`system`・`lanes`の各translatorは同じオブジェクトを直接読み書きする。attempt管理では確定済みメッセージIDの上限256件をリング配列で退避し、ストリーム中のツールインデックスMapを必要になるまで作らず、usage解析を遅延する。Claudeリプレイは、ユーザーメッセージの分類でツール結果・画像・最初のテキストを1回の走査で判定し、サブエージェントのhand-back索引はサブエージェントトランスクリプトがあるときだけ走査する。`translateUser`はツール結果抽出に`flatMap`を使わず必要なときだけ配列を作り、`translateAssistant`は使用量を1回だけ解析する。`narrationOf`は先頭の非空白を走査して`⏵`でなければ先頭行のスライスと`trimStart`を省き、`toolResultText`は単一テキストブロックの高速路とループ結合を使う。12,000メッセージ（3,000ターン相当、ツール呼び出しを含む）の合成トランスクリプトで、`replayClaudeTranscript`が約19.4msから約12.0msへ短縮する。 リプレイのassistant変換とサブエージェント・レーン変換は、本文ブロックの`map(rec)`と`some`走査をやめ、空thinking・tool_useブロックを1回のループで収集する。`attempts`の`turn.start`・`assistant.message`・`assistant.attempt.start`と`messages`の`tool.call`・`tool.result`は、条件付きスプレッドを使わず明示フィールドと条件付き代入で構築する。`confirmInput`は`<bash-stdout>`で始まる入力のときだけ`BASH_OUTPUT`正規表現を実行する。各メッセージ本文100文字の5,000ターン（10,000メッセージ）直線トランスクリプトで、`previewClaudeSession`が約25.0msから約19.6ms（最小値）、中央値が約28.1msから約23.7msへ短縮する。 リプレイのassistant・user変換は`translate()`のディスパッチとラッパーオブジェクト生成を経由せず、翻訳器の`translateAssistantBody`と`translateUserRecord`を直接呼ぶ。同じ構成の同一プロセス交互計測では、中央値が約28.0msから約26.4ms、平均が約27.0msから約26.7msへ短縮する。 その際に出力先のイベント配列を翻訳器へ渡して直接追記し、メッセージごとの配列生成とスプレッドによる連結を省く。ツール呼び出し・結果を含む5,000ターン（20,000メッセージ）の直線トランスクリプトの同一プロセス交互計測で、`previewClaudeSession`が約58.0msから約53.0ms（最小値）、中央値が約72.8msから約63.9msへ短縮する。 ストリーム中の可視テキストは最初の改行までだけ保持し、最初の行が揃った時点でナレーションを一度だけ抽出する。`activityState`は各deltaで蓄積文字列を走査しない。日本語のtext_delta20,000件で`activityState`込みの連続処理が約650msから約7.3ms、先頭行確定後のdeltaでは約692msから約3.4msへ短縮する。

Patchツールのヘッダ解析`patchTargets`は`split('\n')`を使わず`indexOf`で行境界を逐次走査し、更新ハンク内ですでにhunkを見た後の行や、非updateモードでヘッダーになり得ない行はスライスとtrimを行わず読み飛ばす。1ファイル10,000行（290,080文字）のパッチ解析が約422.1µsから約234.4µs、2ファイル20,000行（300,073文字）が約770.6µsから約389.9µsへ短縮する。小さいパッチは約0.9µsで同等。

Claudeサブエージェントのhand-back結果解析は、5,000行418,993文字でTS約533µsからRust約410µs、1,000行82,993文字で約109µsから約92µs、200行16,593文字で約22.3µsから約19.3µsへ短縮する。小さい入力では200行3,389文字がTS約15.46µsからRust約7.05µs、100行1,689文字が約8.67µsから約4.27µs、50行889文字が約5.08µsから約2.89µs、20行409文字が約3.14µsから約2.27µsへ短縮する。256文字未満と非ASCII 512文字未満はTS実装を使う。非ASCIIはUTF-16LE版を使い、CJK 1,000行31,996文字がTS約94.8µsからRust約63.3µs、5,000行163,996文字が約497.9µsから約315.9µs、15,000行498,996文字が約1,363.5µsから約950.6µsへ短縮する。

Claudeの作業行詳細`activityDetail`は、512文字を超える入力では先頭のJS空白を飛ばし、タブ・CR・LFの連続を1スペースへ畳みながら先頭60コード単位までを組み立て、60単位を超えた時点で残りを走査せず省略記号を付ける。タブ・改行を含む長いコマンド入力100,000文字で約202.9µsから約0.81µs、20,000文字で約43.9µsから約0.78µs、5,000文字で約11.4µsから約0.81µsへ短縮する。512文字以下は従来の正規表現を使う。 `createClaudeActivityPublisher.fold`は、フェーズと表示行が変わらないときに`WorkingActivityView`を生成せず早期returnし、thinking・waiting・doneの翻訳済み定数文言をロケール単位でキャッシュして`claudeText`を毎回呼ばない。言語が変わったときは新しいロケールで再計算する。10万回の`fold(translator.activityState(), false)`が約13.4msから約3.1msへ短縮する。

Claude Grep結果の解析は、一致行を含む出力12,647文字でTS約62.9µsからRust約34.5µs、64,119文字で約317µsから約169µs、322,599文字で約1,609µsから約848µs、1,305,399文字で約6,746µsから約3,420µsへ短縮する。小さい入力では100行2,581文字がTS約19.15µsからRust約12.24µs、50行1,280文字が約9.85µsから約7.04µs、20行500文字が約4.28µsから約3.67µsへ短縮する。512文字未満はTS実装を使う。ASCII 10,000行（496,691文字）のRust直接計測で約2,111µsから約1,638µs、単一パス20,000行（657,788文字）で約2,987µsから約2,394µs、混在2,000行（63,786文字）で約625µsから約567µsへ短縮し、CJK 5,000行（195,588文字）は約718µsで同等。
Claudeのナレーション抽出`narrationOf`は、1,024コード単位以上の先頭行で先頭4,096コード単位の候補だけをRustへ渡す。1MBの`⏵`ナレーション行はTS約893.4µsからRust約27.1µsへ短縮し、4KBの先頭行は約4.5µs、18文字の短い行はTS約0.3µsを維持する。

メンション解析は、5,181文字・100メンションでTS約60.23µsからRust約26.52µs、12,889文字・1,000メンションで約301.51µsから約181.36µs、引用付き100メンションで約42.95µsから約24.13µsへ短縮する。512文字未満、65,536文字超、`@`が8個未満の疎な入力はTS実装を使う。`@`1,000個の13,000文字入力で約92.2µsから約55.3µs、1,000メンションを含む41,000文字入力で約99.3µsから約71.3µs、CJKメンションの28,000文字入力で約99.9µsから約83.9µsへ短縮する。 65,536文字超では、200,000文字の高密度入力が約1,180.6µsからRust約448.7µs、1,000,000文字の高密度入力が約5,943.2µsから約2,271.2µs、CJK 126,000文字が約1,324.3µsから約308.8µsへ短縮する。

ライブ出力末尾は、密な改行チャンクでRustを使う。1KB（500改行）がTS約7.32µsからRust約3.78µs、4KB（2,000改行）が約30.92µsから約4.89µs、16KB（8,000改行）が約125.11µsから約15.06µs、16KBの通常行が約16.27µsから約12.32µs、1MBの疎な改行（400,000改行＋200,000文字末尾）が約6,252µsから約945µsへ短縮する。散文・長行・1MB通常行などはTS経路を使う。 TS追記経路は行数を追記チャンクの末尾文字だけで求め、改行のないテキストの文字上限超過では改行探索と改行数の再走査を省く。小チャンク100,000回で、改行なしの1行が約64.6msから約49.6ms、10文字ごと改行が約11.2msから約5.0ms、複数行小チャンクが約14.4msから約5.0msへ短縮する。文字上限・行上限で切り詰めた結果は、元の入力が上限の2倍を超える場合にフラットなコピーへ差し替え、巨大な入力文字列への参照を残さない。8,000,000文字の改行なし入力を追記した後の保持ヒープが約7.8MBから約18KiBへ短縮する。

行範囲スライスは、2.8MB（112,000行）の1行抽出がTS約1,868µsからRust約840µs、100行抽出が約1,919µsから約371µs、全体抽出が約5,154µsから約1,744µs、1MB全体で約1,750µsから約575µs、100KB 100行で約54.1µsから約13.0µsへ短縮する。8,192文字未満や先頭1,024文字に改行のない入力、孤立サロゲート、WASMなしはTS実装を使う。非ASCIIの大きなファイルはUTF-16LE版を使い、UTF-8変換とJSの行配列生成を省く。CJK 100,000行（1,788,890文字）の1行抽出がTS約2,011µsからRust約1,370µs、100行抽出が約1,764µsから約856µs、全体抽出が約3,476µsから約1,557µsへ短縮する。CJK 50,000行（888,890文字）の100行抽出がTS約886µsからRust約420µs、CJK 200,000行（1,488,890文字）の100行抽出が約4,746µsから約913µs、ASCII/CJK混在100,000行（1,588,890文字）の100行抽出が約2,204µsから約791µsへ短縮する。

DSHサブエージェントの確定出力は、約109万文字の通常行（25,000行）でTS約410.5µsからRust約133.9µs、約107万文字の短行（45,000行）で約712.1µsから約253.0µsへ短縮する。非ASCIIを含む大きな出力はUTF-16LE版を使い、公開`SubagentActivityStore`の中央値でCJK 960,000文字がTS約1,097.5µsからRust約814.6µs、CJK 1,920,000文字が約2,404.7µsから約1,148.6µs、絵文字650,000文字が約1,261.4µsから約267.5µs、ASCII先頭＋CJK混在641,000文字が約650.9µsから約244.4µsへ短縮する。200,000文字未満・改行の少ない長行・孤立サロゲート・WASMなしはTS経路を使う。ライブのトークン追記は`outputEvents`と`output`を行ごとに増分更新し、継続行に改行がない場合は連結済み文字列を分割し直さない。 継続行の更新は新しい行オブジェクトを明示フィールドで作り、WeakSetの削除を省く。単一行100,000文字を10,000チャンクで追記する`appendOutput`が約24.3msから約1.1ms、200,000文字・100行を10,000チャンクが約8.6msから約1.1ms、5,000行の各チャンク追記が約7.8msから約2.0msへ短縮する。 `SubagentActivityStore`のスナップショットは、公開後の出力行とツール呼び出しを書き換えず、変更時は新しいオブジェクトへ差し替える。`cloneSubagentState`は配列だけを浅く複製し、行・ツールオブジェクトをdeep cloneしない。100サブエージェント（各160行・200ツール）保持時の`snapshot`が約287µsから約25.8µs（3回の中央値）、1サブエージェント（160行・200ツール）での10,000回の`appendOutput`＋`snapshot`が約28.9msから約6.5msへ短縮する。旧スナップショットは後続の追記・ツール結果・終了で変化しない。 新しい行だけで160行を超える巨大な複数行deltaは、先頭から順に積んでspliceせず、末尾から最大160区間だけを逆走査し、保持する行だけをフラットな文字列へ切り出して`outputEvents`と`output`を直接作る。100,000行・約1MBのdeltaを既存tailへ追記する処理が約97.1msから約0.8ms、CJK 50,000行が約17.6msから約0.7msへ短縮し、300,000行入力後の保持ヒープは約21KiBになる。 `SubagentActivityStore`はエージェントごとにツールID→配列位置のMapを遅延構築し、`recordTool`と`tool/result`の位置探索に線形走査を使わない。run切替・resetでツール配列をクリアするときは索引も破棄する。20,000ツールを順次追加する処理が約636.1msから約7.7ms、20,000ツール保持時に20,000回の`recordTool`更新が約582.1msから約4.0ms、20,000回の`tool/result`更新が約1,464.5msから約12.0msへ短縮する。5,000ツールでは追加が約103.8msから約2.2ms、更新が約301.6msから約6.6ms、結果更新が約401.8msから約13.9msへ短縮する。

セッションログのフレーム再同期は、正常なチェーンをJS経路のまま処理する。公開`resyncFrames`のRust有効/無効で、100フレームが約1.5〜2.6µs、2,500フレームが約29〜31µs、20,000フレームが約228〜287µs、80,000フレームが約0.97〜1.57msで、実質同等だった。末尾が切れたフレーム鎖を90%の非マジック前置きの後に置いた病的な窓では、128KBがTS約378.7µsからRust約37.3µs、512KBが約5,983µsから約159.9µs、1MBが約23,569.8µsから約300.4µs、4MBが約369,182.7µsから約1,153.8µsへ短縮する。マジックなしの窓はネイティブ探索で128KB約1.1µs、512KB約4.7µs、1MB約10.1µs、4MB約36.6µsだった。

バックエンド診断のRust化は、ANSI除去・秘密情報の秘匿・ホームパス置換を1回のWASM呼び出しにまとめる。公開`cleanAgentDiagnostic`のRust有効/無効比較では、1KB平文がTS約7.79µsからRust約4.63µs、1KB ANSIが約8.96µsから約3.70µs、1KBホームパスが約12.06µsから約5.52µs、4KB平文が約24.51µsから約14.19µs、4KB ANSIが約37.11µsから約14.49µs、4KBホームパスが約43.50µsから約19.31µs、4KB秘密情報が約32.79µsから約29.38µs、4KB混在が約57.72µsから約52.02µsへ短縮する。64文字の混在行は約3.11µsから約2.54µs、200KBの入力は4096文字へ制限した後で約24.37µsから約14.19µsへ短縮する。 `createStderrRingBuffer`のUTF-8切り詰めは、上限バイト数より長い行では全体のUTF-8長を計測せず、先頭`budget`コード単位だけを二分探索する。1MB行の`push`がASCII約27.1µsから約4.9µs、CJK約93.1µsから約8.2µs、絵文字約78.8µsから約10.1µs、CJK 20,000文字が約9.4µsから約5.6µsへ短縮し、短い行は約0.21µsで同等。

文字幅`stringWidth`は、CJK文字列64文字でTS約1.55µsからRust約0.67µs、192文字で約4.50µsから約1.34µs、486文字で約11.31µsから約3.15µsへ短縮する。英数字混在128文字は約0.34µsで同等、絵文字混在128文字は約8.88µsから約2.36µsへ短縮する。

working-activityのナレーション抽出`extractNarration`は、Rustの単一カーネル呼び出しで行探索・サニタイズ・文境界・80セルへの切り詰めまで行う。TS実装（`cutToWidthRust`併用）との比較では、英語ナレーションはバッファ64文字で約3.42µsから約2.12µs、128文字で約3.79µsから約1.92µs、300文字で約3.49µsから約1.97µs、1,024文字で約3.69µsから約2.59µsへ短縮する。CJKは64文字が約3.04µsから約2.17µs、300文字が約2.82µsから約2.28µs、漢字直後の英語散文を含む300文字が約2.39µsから約1.70µsへ短縮する。改行のない長い1行は64文字で約2.07µsから約1.33µs、300文字で約4.26µsから約3.21µs、1,024文字で約11.19µsから約8.11µsへ短縮する。8文字未満と1,024文字超はTS経路を使い、2,048文字以上のCJKや4,096文字の散文ではRustの後方走査が重くなるためRustを使わない。`detailFor`は16文字のパスで約4.44µsから約1.51µs、64文字で約9.08µsから約3.86µs、128文字で約15.43µsから約4.71µsへ短縮する。

検索スニペットの再マップは、UTF-8バイト走査と出力構築・boundary作成の1パス化、範囲オフセット解決の単一走査化で適用下限を下げた。`SnippetSpan`は固定幅`u32`フィールドへ縮小し、wasm32で1件28バイトから20バイト、64ビットネイティブで56バイトから20バイトにした。ハイライト重なりと最初のハイライト終端はスパン構築時に同じ1パスで求める。Rust再マップは96文字のASCIIがTS約3.37µsから約2.38µs、128文字のASCIIが約4.42µsから約2.64µs、128文字の混在が約4.61µsから約3.49µs、128文字のCJKが約4.75µsから約4.24µs、192文字のASCIIが約6.50µsから約3.20µs、CJKが約6.94µsから約5.34µs、512文字のASCIIが約24.8µsから約5.8µs、CJKが約23.6µsから約11.3µsへ短縮する。96文字未満のASCII/ANSIと128文字未満の非ASCIIはTS実装を使う。クリップ`clipHighlightedSnippet`も単一絵文字・ZWJ・国旗・キーキャップをRustで処理し、512文字のCJKスニペットでTS約83.4µsからRust約35.5µs、単一絵文字が約100.8µsから約33.2µs、ZWJが約68.8µsから約22.9µs、国旗が約82.9µsから約26.6µs、1,024文字ではCJKが約164.8µsから約67.5µs、単一絵文字が約196.4µsから約62.4µs、ZWJが約138.3µsから約41.3µs、国旗が約166.0µsから約49.6µsへ短縮する。分解アクセントやテキストプレゼンテーション絵文字＋VS16を含む512文字では、アクセント付きテキストがTS約64.9µsからRust約23.1µs、NFDテキストが約53.0µsから約17.8µs、⚠️・✈️・©️などの絵文字が約97.2µsから約23.9µs、1,024文字ではそれぞれ約132.8µsから約41.8µs、約104.5µsから約31.9µs、約201.2µsから約44.5µsへ短縮する。

working-activityの`sanitizeFragment`はUTF-16LE入出力で、CJK 512文字を約2.9µs、1,024文字を約5.3µs、ANSI混在512文字を約2.1µs、1,024文字を約3.7µsで処理する。

working-activityの`shorten`は上限幅に達した時点で残りの入力を読まない1パス処理で、1,000,000文字のコマンドで約9,233µsから約89.3µs、CJK 66,000文字で約1,672µsから約31.3µs、絵文字100,000文字で約3,304µsから約129µsへ短縮する。`detailFor`は同じ入力で約13,409µsから約4,432µs、CJKで約1,960µsから約321µs、絵文字で約3,779µsから約644µsへ短縮し、`activity_sanitize_fragment_shorten_utf16`の結合路ではさらに1,000,000文字が約849µs、CJK 66,000文字が約65µs、絵文字100,000文字が約105µsへ短縮する。CSIを含む1,000,000文字は約560µs、CSI付き15,000行は約767µs、OSC開始（ESC]）を含む1,000,000文字はフォールバックし約5,547µs、15,000行は約2,852µsで処理する。`sanitizeFragment`自体はESCなし1,000,000文字が約4,322µsから約3,599µs、CJK 66,000文字が約335µsから約252µs、絵文字100,000文字が約462µsから約446µsへ短縮する。整形不要なクリーン入力では未変更高速路を使い、ASCII 1,000,000文字が約3,599µsから約2,257µs、CJK 80,000文字が約191µs、絵文字125,000文字が約306µsで処理する。10,000ケースのランダムな短縮入力（結合文字・ZWJ・variation selector・CJK・絵文字・U+094D・上限0〜1e9・負値を含む）で、`shortenRust`が値を返すケースはTS参考実装と差分0、U+094Dを含むケースは必要に応じてTSへフォールバックする。

`openStepToolCallIds`は最後のturn/start・turn/end・step/end以降だけを走査し、`collectRecentActivity`は最新のuser/assistantメッセージ12件を末尾から集める。200,000イベントの合成列（末尾に境界と発言）で、`openStepToolCallIds`が約10,887µsから約0.7µs、`collectRecentActivity`が約8,010µsから約1.7µsへ短縮する。

## Markdown前処理・ANSIラン解析

`rust/crates/dsh-tui-markdown`は、Markdownレンダリングの前後で走る文字列処理をWebAssemblyで担当する。

- プロンプトXMLタグ除去: `stripPromptXMLTags`と同じ規則で`<commit_analysis>`、`<context>`、`<function_analysis>`、`<pr_analysis>`ブロックを削除し、JSと同じ空白規則で前後をトリムする。Rust実装はタグごとの文字列生成をやめ、静的パターン・2文字目での候補ディスパッチ・閉じタグ不在のメモを使い、未閉鎖タグが連続しても再探索しない。`stripPromptXMLTags`は`<`を含まない入力をWASMへ渡さず、TSの`trim`だけを返す。分析タグの開始を含む入力だけRustを使い、それ以外の`<`を含むテキストはTS正規表現を使う
- ANSI SGRラン解析: ハイライト結果の`\x1b[...m`を解析し、テキストと色（`rgb(...)`、`ansi256(...)`、ANSI16）のランへ変換する。`parse_ansi_runs_spans_utf16`は入力文字列をUTF-16LEコード単位で走査し、テキスト本体をコピーせず元文字列内のコード単位オフセットと色コードの一覧を返す。返却は`u32 total_runs`＋各ランの`(u32 start, u32 end, u32 packed_color)`。`packed_color`は0=色なし、上位2ビット1=ANSI16コード、2=ansi256インデックス、3=RGBの24ビット値。TS側は元文字列をsliceしてランを組み立て、同じ色コードの文字列を共有キャッシュで再利用する
- 行分割: `parse_ansi_lines_spans_utf16`は同じ走査で行ごとのランを返す。返却は`u32 line_count`＋`u32 total_runs`＋行ごとの`u32 run_count`＋各ランの`(start, end, packed_color)`。TS側は元文字列のスライスから行配列を復元し、空行と末尾改行後の空行をこれまでと同じ規則で保持する
- 互換フォールバック: ANSI16の既知外コードやRGB・ansi256の範囲外値は`-1`を返し、TS側は従来のJSON形式ABI（`parse_ansi_runs`／`parse_ansi_lines`）またはTS実装へフォールバックする
- ABI: `alloc`、`dealloc`、`strip_prompt_xml_tags`、`parse_ansi_runs`、`parse_ansi_lines`、`parse_ansi_runs_spans_utf16`、`parse_ansi_lines_spans_utf16`、`result_ptr`
- 入力に孤立サロゲートが含まれる場合はTS実装へフォールバックする
- Markdownの字句解析（marked）とシンタックスハイライト本体（cli-highlight/highlight.js）はTSのまま維持する
- 探索順: 環境変数`DSH_TUI_MARKDOWN_WASM`、カレントディレクトリ配下の`rust/target/wasm32-unknown-unknown/release/dsh_tui_markdown.wasm`、モジュールの親ディレクトリ
- WASMが見つからない場合や`DSH_TUI_MARKDOWN_RUST=0`の場合はTS実装を使う
- 描画側は1回の同期描画パス内でOSC 8ハイパーリンク対応の判定を1回にまとめ、リンク生成にもその結果を渡す。`applyMarkdown`と`formatToken`の呼び出しごとに判定し直すため、テストや実行中の環境変数変更は次の描画から反映される

ANSI SGRラン解析は、JSON返却をやめてUTF-16LEオフセットのスパン返却にすることで、大きなハイライト結果のシリアライズと再パースを省いた。変更前のJSON返却Rust経路と比較すると、430,000文字・10,000行・30,000ランで約15,953µsから約2,076µs、1,450,000文字・50,000行・100,000ランで約52,951µsから約8,059µs、1,420,000文字・20,000行・100,000ランで約52,108µsから約7,208µs、888,891文字・1行・50,000ランで約25,515µsから約4,021µsへ短縮する。TS経路（5,446µs、20,394µs、15,297µs、7,132µs）より約2.6〜3.1倍速い。860文字・20行の小入力も約6.1µsでTS約10.5µsより速い。

Markdown描画は、300KBの合成ドキュメントで`applyMarkdown`が約83.1msから約77.2ms、75KBで約14.0msから約11.2ms、19KBで約3.3msから約2.8msへ短縮する。 XMLタグ除去は`<`多用300,000文字が旧Rust約11,471µsから約259µs、HTMLタグ405,000文字が約7,270µsから約350µs、分析ブロック370,000文字が約1,221µsから約504µs、未閉鎖タグ170,000文字が約634,194µsから約438µsへ短縮する。`<`を含まない3,584文字の`stripPromptXMLTags`は約2.42µs/callから約0.057µs/callへ短縮する。

孤立サロゲート判定を`isWellFormed()`へ置き換えた効果は、100,000コード単位の文字列を2,000回判定した計測で、ASCIIが約409msから計測分解能未満、日本語70,000コード単位が約246msから約5.2ms、絵文字100,000コード単位が約380msから約17.0msへ短縮する。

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
- `stringWidth.ts`はANSI処理後の非ASCII部分が64コード単位以上でRustの簡易経路を試し、結合対象を含む文字列では全文字経路を使う。孤立サロゲートと、非インド文字の基底に結合するU+094Dを含む文字列はIntl.Segmenter経路へフォールバックする
- `truncateToWidth`は32コード単位以上でRustを使い、簡易経路が使えない場合は全文字経路を使う
- `wrapText`のtruncate系モードは、ASCII印字可能文字・かな・CJK漢字・ハングル音節・全角英数記号だけで構成される場合に限り、Rustで切り詰め結果を生成する。それ以外はTS実装へフォールバックする
- 安全切り詰め: `truncate_end_safe_utf16`、`truncate_start_safe_utf16`、`truncate_middle_safe_utf16`は、ASCII印字可能文字・CJK句読点（U+3000〜U+3029、U+3030〜U+303E）・ひらがな・カタカナ（U+30A1〜U+30FC）・CJK拡張A・CJK統合漢字・ハングル音節・全角英数記号だけで構成される文字列をUTF-16単位で直接走査し、末尾・先頭・中央省略の結果または「そのまま収まる」を返す。`truncateWidth`と`tailWidth`は非ASCIIかつ64コード単位以上、または256コード単位以上でRustを使い、短いASCIIはTSの高速経路を維持する。`truncateMiddle`は64コード単位以上でRustを使う。それ以外の文字を含む入力や短い入力はTS実装へフォールバックする
- 折返し: `wrap_width_safe_utf16`は同じ安全文字集合の文字列をUTF-16単位で直接走査し、改行・空白の語境界・CJKの文字単位改行を`wrapWidth`と同じ規則で処理して、行ごとのUTF-16長と本文をバイナリで返す。`wrapWidth`は非ASCIIかつ64コード単位以上、または128コード単位以上でRustを使い、短いASCIIはTSの高速経路を維持する。`wrap_path_width_safe_utf16`はパスを空白境界や改行を使わず文字単位で詰める`wrapPathWidth`の規則を同じ安全文字集合で処理し、32コード単位以上でRustを使う。それ以外の文字を含む入力や短い入力はTS実装へフォールバックする
- 相対パス切り詰め: `truncate_relative_safe_utf16`は同じ安全文字集合の相対パスをUTF-16単位で直接走査し、`truncateRelative`の規則（全体が収まればそのまま、収まらなければ`…/`の下に深いセグメントから順に収まるだけ保持、1セグメントも入らなければ末尾省略）を処理する。`truncateRelative`は32コード単位以上でRustを使い、短いパスはTSの高速経路を維持する。それ以外の文字を含む入力はTS実装へフォールバックする
- ABI: `alloc`、`dealloc`、`string_width_simple`、`truncate_to_width_simple`、`truncate_plain`、`truncate_end_safe_utf16`、`truncate_start_safe_utf16`、`truncate_middle_safe_utf16`、`truncate_relative_safe_utf16`、`wrap_width_safe_utf16`、`wrap_path_width_safe_utf16`、`code_point_simple_width`、`string_width_full`、`truncate_to_width_full`、`result_ptr`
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
- `node scripts/verify-packed-row-budget.mjs`
- `node --import tsx/esm scripts/verify-session-tree.tsx`
- `node --import tsx/esm scripts/verify-session-model-recovery.ts`
- `node --import tsx/esm scripts/verify-session-emptiness.ts`
- `node --import tsx/esm scripts/verify-session-list-metadata.ts`
- `node --import tsx/esm scripts/verify-session-index.mjs`
- `node --import tsx/esm scripts/verify-session-browser.mjs`
- `node --import tsx/esm scripts/verify-session-search.tsx`（Rust経路と`DSH_TUI_SESSION_RUST=0`のTS経路）
- `node --import tsx/esm scripts/verify-session-kinds.mjs`
- 1,200ケースのランダムな検索スニペット（ANSI・制御文字・日本語・予算境界を含む）で、`clipHighlightedSnippet`のRustとTSの出力差分0
- 12,000ケースのランダムな検索スニペット（ANSI・制御文字・bidi・日本語・韓国語・絵文字・結合文字・予算境界・空文字列を含む）で、`sanitizeHighlightedSnippet`と`clipHighlightedSnippet`のRust有効/無効の公開出力差分0
- 20,000ケースのランダムなASCII/非ASCII入力（CR/LF・空白・タブ・CJK・絵文字・結合文字・NUL・予算境界・サロゲート境界を含む）で、`previewIndented`のRust有効/無効の公開出力差分0。6,000ケースのランダムな非ASCII入力（CJK・絵文字・CR/LF・JS空白・NUL・サロゲート境界を含む）と手動境界ケースでも公開`previewIndented`がTS実装と一致し、`verify-transcript-preview-retention.mjs`（`--expose-gc`）、`verify-plugin-command-output.mjs`、`verify-codex-chat.tsx`を両モードで通過
- 20,000ケースのランダム入力で、`replaceLiteral`の`replaceAll`と`split/join`の出力差分0
- 20,000ケースのランダムな絵文字・結合文字スニペット（単一絵文字、ZWJ、肌色、タグ国旗、キーキャップ、国旗、テキストプレゼンテーション、結合文字、孤立サロゲート、CJK、予算境界を含む）で、`sanitizeHighlightedSnippet`と`clipHighlightedSnippet`のRust有効/無効の公開差分0
- 25,000ケースのランダムな分解アクセント・VS16・結合記号スニペット（NFD、結合ダイアクリティクス、囲み結合記号、VS15/VS16、テキストプレゼンテーション絵文字、絵文字シーケンス、インド系結合文字、CJK、予算境界を含む）で、`sanitizeHighlightedSnippet`と`clipHighlightedSnippet`のRust有効/無効の公開出力差分0
- 6,000ケースのランダムなイベント列（assistant/message・assistant/chunk・text-chunks・reasoning-chunks・tool-call-chunks・通常イベント）で、`prepareReplayEvents`の出力が旧実装と一致し、`verify-session-preview.ts`、`verify-session-browser.mjs`、`verify-session-tree.tsx`、`verify-session-search.tsx`、`verify-trace-projection.mjs`、`verify-plugin-command-output.mjs`を両モードで通過
- 5,000ケースのランダムなJSONL入力（空行・CRLF・末尾改行・不正JSON・null・配列・プリミティブ・空白付き行を含む）で、`parseJsonl`の出力が旧`split`実装と一致。2,000ケースの圧縮zstdフレームで`decodeFrame`が旧実装と一致し、magic探索オフセットもバイト単位走査と一致
- 10,000ケースのランダムなXMLタグ入力（4種の開始/終了タグ・入れ子・未閉鎖タグ・CRLF・CJK・絵文字・`<`多用を含む）で、`stripPromptXMLTags`のRust経路とTS正規表現の公開出力差分0。`verify-markdown-render.tsx`、`verify-markdown-batch-d.tsx`、`verify-markdown-token-coverage.ts`、`verify-markdown-codebox-performance.tsx`、`verify-streaming-markdown-blocks.tsx`、`verify-streaming-markdown-spacing.tsx`、`repro-diff-split.tsx`をRust有効と`DSH_TUI_MARKDOWN_RUST=0`で通過
- 5,000ケースのランダムなANSI入力（SGRの色・RGB・ansi256・ANSI16・リセット・未知コード・範囲外RGB・空行・CRLF・CJK・絵文字・ESCなしを含む）で、`parseAnsiRunsRust`と`parseAnsiLinesRust`の公開出力がTS参考実装と一致し、`verify-markdown-render.tsx`、`verify-markdown-batch-d.tsx`、`verify-markdown-token-coverage.ts`、`verify-markdown-codebox-performance.tsx`、`verify-streaming-markdown-blocks.tsx`、`verify-streaming-markdown-spacing.tsx`、`repro-diff-split.tsx`をRust有効と`DSH_TUI_MARKDOWN_RUST=0`で通過
- 7,000ケースのランダムなCodexコマンド入力（POSIX/PowerShellラッパー・単一/二重引用符・エスケープ・NUL・スイッチ・Unicode・空白・長いトークンを含む）で、`commandTitle`と`unwrapShell`の出力が従来実装と一致し、`verify-codex-rpc.ts`、`verify-codex-translate.ts`、`verify-codex-approvals.ts`、`verify-codex-chat.tsx`を両モードで通過
- 500ケースのランダムな`commandExecution`項目（コマンド、シェルラッパー、cwd、source、status、exitCode、出力、0〜5件のアクション・未知アクションを含む）で`toolCallOf`と`toolResultOf`の出力が旧実装と一致。4パターンの呼び出し＋結果変換速度を計測し、`verify-codex-translate.ts`、`verify-codex-live-replay.ts`、`verify-codex-advanced.ts`、`verify-codex-controls.ts`、`verify-codex-child-output.ts`、`verify-codex-subagents.ts`、`verify-session-preview.ts`、`verify-background-extraction.ts`、`verify-jobs-progress-timeline.ts`、`verify-jobs-panel.tsx`、`verify-jobs-side-panel.tsx`、`verify-jobs-transcript-group.tsx`、`verify-agent-event-invariants.ts`、`verify-session-v3.ts`を両モードで通過
- 6,000ケースのランダムなパッチ入力（Add/Update/Delete、`Move to:`、Begin/End Patch、ハンク行、CRLF、空行、先頭空白付き、不正ヘッダー、日本語パス、重複パスを含む）で、`patchTargets`の出力が旧実装と一致。`verify-apply-patch-title.ts`、`verify-diff-patch.tsx`、`verify-tool-card-completeness.tsx`を両モードで通過
- 3,000ケースのランダムなチャンク列（空チャンク・改行のみ・CRLF境界跨ぎ・単独CR・上限超過・スキップ中の次行・空白行を含む）で、`createLineSplitter`と`createStderrSink`の出力が旧実装と一致。`verify-codex-rpc.ts`、`verify-codex-proxy-transport.ts`、`verify-shutdown-stderr.tsx`、`verify-child-stderr.tsx`、`verify-claude-headless.tsx`を両モードで通過
- 1,500ケースのランダムなCodexタスク出力操作列（`aggregatedOutput`再設定・空更新・64KiB境界・ASCII/CJK/絵文字・サロゲート分割・孤立サロゲート・巨大deltaを含む）で、`readOutput`が旧tail実装と一致。600ケースのランダムな通知済みタスク操作列（出力delta・`flushOutput`・空出力を含む）で、`task.output`イベント列と最終出力が旧実装と一致。`verify-codex-advanced.ts`、`verify-codex-child-output.ts`を両モードで通過
- 1MBの`commandOutputDelta`を5回通知する処理をASCII・CJK・改行入力で計測し、8MB入力後の保持ヒープを`--expose-gc`で確認。15系列×30ステップのランダムdelta列（空・CJK・絵文字・孤立サロゲート・64KiB超を含む）と70,000個の微小chunk列（512超のchunk結合を跨ぐ）で、`BoundedTail`の出力が旧実装と一致することを確認。100文字CJK deltaの100,000回追記が約110.2msから約23.0ms、20文字CJKが約24.2msから約21.1msへ、1MB delta 5回がASCII約2.4msから約1.7ms・CJK約6.9msから約4.7msへ短縮することを確認。`verify-codex-advanced.ts`、`verify-codex-translate.ts`、`verify-codex-live-replay.ts`、`verify-codex-child-output.ts`、`verify-background-extraction.ts`、`verify-jobs-progress-timeline.ts`、`verify-jobs-panel.tsx`、`verify-jobs-side-panel.tsx`、`verify-jobs-transcript-group.tsx`、`verify-session-preview.ts`、`verify-session-v3.ts`を両モードで通過
- 128端末保持時の10万回の`commandOutputDelta`通知で速度を確認。`verify-codex-advanced.ts`、`verify-codex-child-output.ts`、`verify-codex-live-replay.ts`、`verify-codex-lifecycle.ts`、`verify-codex-plans.ts`を両モードで通過
- 偽トランスポートで10万件のCodex通知を流し、単一sinkへの配送速度を確認。`verify-codex-rpc.ts`、`verify-codex-hub.ts`、`verify-codex-reconnect.ts`、`verify-codex-proxy-transport.ts`、`verify-codex-live-replay.ts`、`verify-codex-advanced.ts`を両モードで通過
- 2,000ケースのランダムなターン項目追加・更新列（項目の重複・空配列・ネスト値・文字列・nullを含む）で、増分の文字数重みが全体再計算と一致。`verify-codex-catalog-history.ts`、`verify-codex-lifecycle.ts`、`verify-codex-input.ts`、`verify-codex-subagents.ts`、`verify-codex-advanced.ts`を両モードで通過
- 5,000ケースのランダムなイベント列と増分fold（user/assistant/tool/title/turn-end、空本文、Unicode空白、タイトルの空更新、部分再foldを含む）で、`foldAgentViewEvents`の出力が旧実装と一致し、`verify-agent-view.mjs`、`verify-agent-view-ui.tsx`、`verify-agent-teams-compat-0.2.0.ts`を両モードで通過
- ACP翻訳器の累積content更新（追加・同値・短縮・非接頭置換・複数ブロック結合）で`tool.output`イベントが従来仕様と一致し、フラットな累積文字列の更新速度を確認。`verify-acp-backend.ts`、`verify-acp-custom-registry.ts`、`verify-acp-followup-queue.ts`、`verify-acp-commands-ux.tsx`、`verify-agent-event-invariants.ts`、`verify-session-preview.ts`を両モードで通過
- ACPで200ツール保持時のメッセージチャンク100,000回の処理速度を確認し、終端ツールの`tool.result`が次のチャンクで従来順序にsettleされることをローカル検証。
- ACPの`tool_call_update`マージを15系列×400更新のランダム列（null/undefined・未知フィールド・追加フィールド・終端状態・未知IDを含む）で旧実装と比較し、`toolCallOf`とイベント列が一致。20,000回の更新速度を単一ツール・100ツール保持で計測し、`verify-acp-backend.ts`、`verify-acp-commands-ux.tsx`、`verify-acp-custom-registry.ts`、`verify-acp-followup-queue.ts`、`verify-agent-event-invariants.ts`、`verify-session-v3.ts`を両モードで通過`verify-acp-backend.ts`、`verify-acp-custom-registry.ts`、`verify-acp-followup-queue.ts`、`verify-acp-commands-ux.tsx`、`verify-agent-event-invariants.ts`、`verify-session-preview.ts`を両モードで通過
- 子stderrの1チャンク・230チャンク配信とACP RPCの行分割を確認し、`verify-child-stderr.tsx`、`verify-shutdown-stderr.tsx`、`verify-acp-backend.ts`を両モードで通過。サブエージェント状態の単体取得・スナップショット分離を確認し、`verify-subagent-settle.tsx`、`verify-subagent-stream-batching.tsx`、`verify-subagent-description-binding.ts`、`verify-subagent-failure.ts`、`verify-claude-subagents.ts`、`verify-codex-subagents.ts`を両モードで通過
- 5,000ケースのランダムな`clampToolText`入力（上限前後・ASCII/CJK/絵文字・サロゲートペア分割・孤立サロゲートを含む）で旧実装と一致。`verify-migrate-parse.mjs`、`verify-migrate.mjs`、`verify-migrate-browse.mjs`を両モードで通過
- 20,009ケースのランダムな`normalizeTitle`入力と境界入力（ASCII/CJK/絵文字・サロゲートペア・孤立サロゲート・全JS空白・長い空白列・80/81コードポイント境界を含む）で旧実装と一致。`verify-migrate-parse.mjs`、`verify-migrate.mjs`、`verify-migrate-browse.mjs`を両モードで通過
- `oneLine`の3,000ケースのランダム入力（全JS空白・ASCII/CJK/絵文字・孤立サロゲート）とRust直接実行300ケースで旧実装と差分0。`verify-agent-view.mjs`、`verify-agent-view-ui.tsx`、`verify-transcript-preview-retention.mjs`（`--expose-gc`）、`verify-session-preview.ts`、`verify-session-tree.tsx`を両モードで通過
- 3,000ケースのランダムなJSONL入力（CRLF・空行・空白行・不正JSON・null・配列・プリミティブを含む）で、`scanJsonl`のレコード列と不正行数が`parseJsonl`と一致。`verify-migrate-parse.mjs`、`verify-migrate.mjs`、`verify-migrate-browse.mjs`を両モードで通過
- 5,000ケースのランダムなJSONL入力（空行・CRLF・末尾改行・不正JSON・null・配列・プリミティブ・空白付き行・`{`始まりを含む）で、`parseJsonl`と`scanJsonl`の出力が`trim`判定の参照実装と一致。
- ツール呼び出し・結果を含む5,000ターン（20,000メッセージ）の直線トランスクリプトで、Claudeリプレイの共有イベント配列化を同一プロセスA/B計測。`verify-claude-translate.ts`、`verify-claude-live.ts`、`verify-claude-replay.ts`、`verify-claude-load-older.ts`、`verify-claude-reset.ts`、`verify-claude-session-lifecycle.ts`、`verify-claude-subagents.ts`、`verify-claude-tasks.ts`、`verify-claude-task-tools.ts`、`verify-claude-activity.ts`、`verify-session-preview.ts`、`verify-agent-event-invariants.ts`を両モードで通過Claudeリプレイの直呼び出し化と合わせて`verify-migrate-parse.mjs`、`verify-migrate.mjs`、`verify-migrate-browse.mjs`、`verify-codex-catalog-history.ts`、`verify-session-preview.ts`、`verify-claude-translate.ts`、`verify-claude-replay.ts`、`verify-claude-load-older.ts`、`verify-claude-live.ts`、`verify-codex-live-replay.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- 19,493,677文字・20,000ターンの合成レガシーロールアウトで`codexRolloutPreview`の出力・速度・常駐メモリを確認し、`verify-session-preview.ts`、`verify-codex-catalog-history.ts`を両モードで通過
- 20,000件のアンカー登録・退避を確認し、19,493,677文字・20,000ターンの合成レガシーロールアウトで`codexRolloutPreview`の出力・速度・常駐メモリ・`anchorTurns`の内容を確認。`verify-codex-translate.ts`、`verify-session-preview.ts`、`verify-codex-catalog-history.ts`、`verify-codex-subagents.ts`、`verify-codex-tps.ts`、`verify-codex-async-questions.ts`、`verify-codex-controls.ts`、`verify-codex-reconnect.ts`、`verify-codex-live-replay.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- 20,000ターン・80,001行（20,213,675文字）の合成レガシーロールアウトで`codexRolloutPreview`の速度を確認し、`verify-codex-translate.ts`、`verify-codex-catalog-history.ts`、`verify-codex-live-replay.ts`、`verify-codex-subagents.ts`、`verify-codex-advanced.ts`、`verify-codex-tps.ts`、`verify-codex-async-questions.ts`、`verify-codex-controls.ts`、`verify-session-preview.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-claude-catalog.ts`、`verify-claude-subagents.ts`、`verify-claude-tasks.ts`、`verify-claude-task-tools.ts`、`verify-claude-activity.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- テキストのみのユーザーメッセージ10万件と通常メッセージ20万件で画像別走査・Set生成・質問返信判定の削減量を確認し、`verify-codex-translate.ts`、`verify-codex-live-replay.ts`、`verify-codex-catalog-history.ts`、`verify-codex-subagents.ts`、`verify-codex-advanced.ts`、`verify-codex-tps.ts`、`verify-codex-async-questions.ts`、`verify-codex-controls.ts`、`verify-codex-images.ts`、`verify-codex-lifecycle.ts`、`verify-codex-chat.tsx`、`verify-session-preview.ts`を両モードで通過
- 20,000ターンの合成レガシーロールアウトで`codexRolloutPreview`のアイテムイベント明示フィールド構築・`replayTurns`の無効フェーズ省略を計測。`verify-codex-translate.ts`、`verify-codex-live-replay.ts`、`verify-codex-advanced.ts`、`verify-codex-controls.ts`、`verify-codex-tps.ts`、`verify-codex-catalog-history.ts`、`verify-session-preview.ts`、`verify-codex-child-output.ts`、`verify-codex-subagents.ts`、`verify-background-extraction.ts`、`verify-jobs-progress-timeline.ts`、`verify-projection-golden.ts`、`verify-session-v3.ts`、`verify-tps-backfill.ts`、`verify-usage-event.ts`、`verify-usage-turn-summary.ts`、`verify-thinking-tokens.tsx`、`verify-agent-event-invariants.ts`を両モードで通過
- 20,000ターン・80,001行の合成レガシーロールアウトで、`codexRolloutPreview`のアンカー索引省略を同一プロセスA/B計測。`verify-codex-translate.ts`、`verify-codex-live-replay.ts`、`verify-codex-catalog-history.ts`、`verify-codex-subagents.ts`、`verify-codex-live.ts`、`verify-codex-advanced.ts`、`verify-session-preview.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- 20,000ターン・80,001行の合成レガシーロールアウトで、非圧縮本文の`stat`＋`readFile`読込を同一プロセスA/B計測。`verify-codex-translate.ts`、`verify-codex-live-replay.ts`、`verify-codex-catalog-history.ts`、`verify-codex-subagents.ts`、`verify-codex-live.ts`、`verify-codex-advanced.ts`、`verify-session-preview.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- 存在しないセッションルートへの5,000回の`findSessionLogFile`探索と既存セッションログの読取・一覧・削除・復元を確認し、`verify-resume-legacy-events.mjs`、`verify-packed-row-budget.mjs`、`verify-resume-rename-mru.mjs`、`verify-resume-manage.mjs`、`verify-session-tree.tsx`、`verify-session-titles.mjs`、`verify-session-title-payload.mjs`、`verify-session-v3.ts`、`verify-workspace-session-delete.ts`、`verify-session-list-snapshot.mjs`、`verify-session-index.mjs`、`verify-session-artifact-cache.mjs`、`verify-session-preview.ts`を両モードで通過
- `copyPreview`の短文字列・短スライス・プレビュー保持を確認し、`verify-transcript-preview-retention.mjs`（`--expose-gc`）、`verify-session-preview.ts`、`verify-session-tree.tsx`、`verify-session-v3.ts`、`verify-agent-event-invariants.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-codex-live-replay.ts`、`verify-codex-translate.ts`、`verify-subagent-stream-batching.tsx`、`verify-session-list-snapshot.mjs`、`verify-session-index.mjs`、`verify-migrate-browse.mjs`を両モードで通過
- 欠損PATH22件の`discoverExecutables`1,000回と欠損ホーム構成の`getUserBinDirs`1,000回を計測し、`verify-claude-detect.ts`、`verify-adapter-detection.ts`、`verify-acp-backend.ts`、`verify-update-process-spawn-failure.mjs`を両モードで通過
- 欠損親階層の`readPackageVersion`1,000回とCodexライブdelta10万件を計測し、`verify-claude-detect.ts`、`verify-adapter-detection.ts`、`verify-acp-backend.ts`、`verify-update-process-spawn-failure.mjs`、`verify-codex-translate.ts`、`verify-codex-live-replay.ts`、`verify-codex-advanced.ts`、`verify-codex-controls.ts`、`verify-session-preview.ts`を両モードで通過
- 1ターンに5,000 itemをstarted/completedするpaginatedロールアウトで`codexRolloutPreview`の出力と速度を確認。`verify-session-preview.ts`、`verify-codex-translate.ts`、`verify-codex-catalog-history.ts`、`verify-codex-subagents.ts`、`verify-codex-tps.ts`、`verify-codex-async-questions.ts`、`verify-codex-controls.ts`、`verify-codex-reconnect.ts`、`verify-codex-live-replay.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- 1,000ターン保持時のCodex履歴へ10,000回のitem完了通知を送り、turn索引の速度を確認。Claude翻訳器では確定済みIDのリング退避、ストリーム中ツールMapの遅延生成、usage解析の遅延を確認。`verify-codex-catalog-history.ts`、`verify-codex-translate.ts`、`verify-session-preview.ts`、`verify-codex-reconnect.ts`、`verify-codex-live-replay.ts`、`verify-agent-event-invariants.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-claude-catalog.ts`、`verify-claude-session-lifecycle.ts`、`verify-claude-reset.ts`、`verify-claude-subagents.ts`、`verify-claude-tasks.ts`、`verify-claude-task-tools.ts`を両モードで通過
- 1,200ターン追加後の保持順序・`record()`・`previousTurnId`を確認し、1,000ターン保持時の完了ターン10,000件追加を約209.6msから約21.4msへ短縮。`verify-codex-catalog-history.ts`、`verify-codex-lifecycle.ts`、`verify-codex-live-replay.ts`、`verify-codex-translate.ts`、`verify-codex-reconnect.ts`、`verify-codex-input.ts`、`verify-codex-subagents.ts`、`verify-codex-advanced.ts`、`verify-session-preview.ts`、`verify-session-v3.ts`を両モードで通過
- 1,000 itemを持つCodex履歴ターンへ10,000回のitem完了通知を送り、item索引とin-place更新の速度を確認。`verify-codex-catalog-history.ts`、`verify-codex-translate.ts`、`verify-session-preview.ts`、`verify-codex-subagents.ts`、`verify-codex-tps.ts`、`verify-codex-async-questions.ts`、`verify-codex-controls.ts`、`verify-codex-reconnect.ts`、`verify-codex-live-replay.ts`、`verify-agent-event-invariants.ts`、`verify-session-v3.ts`を両モードで通過

- Claudeフィクスチャの317ケース（プレフィックス・サフィックス・ランダム部分列・空/システムのみ）で`claudeTranscriptHasConversation`の判定が完全リプレイの`conversation`判定と一致。`verify-session-preview.ts`、`verify-claude-replay.ts`、`verify-claude-catalog.ts`を両モードで通過
- 4,000ケースのランダムなイベント列（turn/start・turn/end・step/end・assistant/messageのtool-call・tool/result・ユーザー/アシスタント発言・文字列/ブロック配列content・上限0〜1e9を含む）で、`openStepToolCallIds`と`collectRecentActivity`の出力が旧実装と一致し、`verify-btw.tsx`、`verify-auto-recap.tsx`、`verify-btw-thread.mjs`を両モードで通過
- 8,000ケースのランダムな多ハイライトスニペット（5〜29範囲、重複・隣接・絵文字やZWJをまたぐ境界・ANSI・CJKを含む）で、`sanitizeHighlightedSnippet`と`clipHighlightedSnippet`のRust有効/無効の公開出力差分0
- 10,000ケースのランダム入力（ANSI・制御文字・日本語・絵文字・結合文字・空白・予算境界を含む）で、`cleanRenderText`と`capCells`のRustとTSの出力差分0。U+094D・U+3030・U+303D・U+3297・U+3299を含む入力はTSへフォールバックし、公開関数の出力がTS実装と一致することを確認
- 12,000ケースのランダムな`capCells`入力（ASCII・CJK・韓国語・かな・全角記号・絵文字・結合文字・制御文字・`needs_js_width`対象・サロゲート境界・負値・0・Infinity・1e20を含む）で、UTF-8バイト走査後のRust有効/無効の公開出力差分0
- 4,000ケースのランダムな複数行入力で、`cleanBlockLines`の公開関数の出力がTS実装と一致
- 8,000ケースのランダムなサニタイズ入力（ANSI・制御文字・日本語・韓国語・CJK・絵文字・結合文字・`needs_js_width`対象・上限負値/0/小さい値/Infinityを含む）で、早期打ち切り後の`cleanRenderText`と`cleanRenderSummary`がRust有効/無効で一致
- 6,000ケースのランダムなサニタイズ入力（ANSI・制御文字・bidi・日本語・韓国語・絵文字・結合文字・上限0〜Infinity・30,000文字級のCJK/ASCIIを含む）で、`cleanRenderText`・`cleanRenderSummary`・`cleanBlockLines`・`capCells`・`cleanCommandReport`のRust有効/無効の公開出力差分0
- 6,000ケースのランダム入力で、trajectoryの`previewText`、`preview`、`cleanBlockLines`の公開出力がTS実装と一致
- 10,000ケースのランダムなtrajectory `previewText`入力（日本語・絵文字・結合文字・空白・制御文字を含む）で、Rust経路とTS経路の出力差分0
- 8,000ケース以上のランダム入力（ANSI/制御文字・日本語・絵文字・結合文字・64K境界・200行境界・サロゲート境界を含む）で、`cleanCommandReport`のRust有効/無効の公開出力差分0
- 12,000ケースのランダム入力（ANSI/制御文字・日本語・韓国語・絵文字・結合文字・特殊表示文字・上限0〜Infinityを含む）で、`cleanRenderSummary`のRust有効/無効の公開出力と従来の2回`cleanRenderText`比較の差分0
- `verify-plugin-messages.ts`、`verify-plugin-command-output.mjs`、`verify-session-search.tsx`、`verify-codex-chat.tsx`、`verify-markdown-render.tsx`（Rust有効と`DSH_TUI_SESSION_RUST=0`）
- 50,000ケース以上のランダムなhand-back入力（114〜数千文字の小入力と巨大入力、マーカー・agentId・usageブロックの入れ子・改行・インデント・空白・Unicode・巨大数値を含む）で、`claude_parse_hand_back`のRust直接出力とTS実装の差分0。5,000ケースのランダムなUnicode入力で`claude_parse_hand_back_utf16`がUTF-8版およびTS実装と一致。256文字以上のhand-backを含むreplayイベント列もRust有効/無効で一致
- 10,000ケースのランダムな`activityDetail`入力（JS空白・タブ・CRLF・CJK・絵文字・512/513文字境界・60文字境界を含む）で旧実装と差分0、`verify-claude-activity.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`を両モードで通過
- 8,000ケースのランダムなナレーション入力（先頭空白・制御文字・`⏵`の有無・改行なし・4,096コード単位超の長い先頭行・4,096境界の絵文字サロゲート・小入力を含む）で、`narrationOf`がTS実装と両モードで一致し、`verify-claude-translate.ts`、`verify-claude-replay.ts`、`verify-claude-subagents.ts`を両モードで通過
- 39,000ケース以上のランダムなGrep出力（空・小入力〜数KB、パス中のコロン・日本語・絵文字・孤立サロゲート・行番号境界・CR/LSフォールバックを含む）で、`parse_grep_matches`とTS版`grepMatches`の出力差分0。公開`presentClaudeToolResult`のGrep結果1,000ケースもRust有効/無効で一致
- 20,000ケースのランダムなメンション入力（非引用・引用・未終了引用・重複・`#L`行範囲・巨大桁・先頭ゼロ・CR/LF/JS空白・Unicode・空文字列）で、`extractMentionsRust`の直接出力がTS実装と一致。`verify-mention-lines.ts`、`verify-mention-providers.tsx`を両モードで通過。40ケースの高密度長文（Rust/TS両モード）で`extractMentions`の出力が一致
- 3,000ケースの連続追記と境界入力を含む乱数テスト（0〜18,000文字チャンク、改行密集、絵文字・サロゲート境界、上限200行/16,384コード単位、孤立サロゲート）で、`appendLiveOutputRust`とTS実装の差分0。公開`appendLiveOutput` 600ステップもRust有効/無効で一致、`verify-tool-live-output.tsx`を両モードで通過
- TS追記経路の末尾文字判定と改行なし上限時の分岐を、30系列×400ステップのランダムな追記列（空文字列・連続改行・CRLF・日本語・絵文字・16,384コード単位超の単一行・サロゲート境界含む）で旧実装と比較し、`text`・`breaks`・`dropped`が一致することを確認。`verify-tool-live-output.tsx`を両モードで通過
- 8,000,000文字の改行なし入力と長行中心の入力で、`appendLiveOutput`が返す16,384コード単位のtailが入力全体を保持しないことを`--expose-gc`のヒープ計測で確認。巨大チャンクを含むランダム追記列でも`text`・`breaks`・`dropped`が参考実装と一致し、`verify-tool-live-output.tsx`を両モードで通過
- 30,000ケースのランダムな行範囲スライス入力（空文字列・末尾改行・空行・CR/LF・サロゲート境界・巨大行番号を含む）で、`sliceLinesRust`の直接出力がTS実装と一致。公開`expandMentions`と`buildSelectionBlock`の大ファイル11ケースもRust有効/無効で一致し、`verify-mention-lines.ts`、`verify-mention-providers.tsx`、`verify-file-suggestions.ts`、`verify-ide-channel.tsx`を両モードで通過。4,000ケースのランダムな非ASCII入力（CJK・絵文字・結合文字・CRLF・空行・末尾改行を含む）で、`slice_lines_utf16`と`slice_lines_utf8`の出力が一致し、`sliceLinesRust`の出力がTSの`split('\n')`参考実装と一致（`line_count`はEOF到達時のみ比較）。3,000ケースのランダムな行範囲入力で`mentionRangeBody`がTS参考実装と一致し、`verify-attached-context.tsx`で`expandMentions`と`expandComposerMentions`の出力一致を両モードで確認
- 100サブエージェント（各160行・200ツール）の`snapshot`と1サブエージェントの10,000回`appendOutput`＋`snapshot`を計測し、旧スナップショットの出力行・ツール呼び出しが後続の追記・ツール結果・終了で変化しないことを確認。`verify-subagent-stream-batching.tsx`、`verify-subagent-panel-sync.tsx`、`verify-claude-subagents.ts`、`verify-codex-subagents.ts`、`verify-dsh-child-transcript.ts`、`verify-claude-tasks.ts`、`verify-session-v3.ts`、`verify-agent-teams.ts`、`verify-subagent-description-binding.ts`、`verify-subagent-model-route.tsx`、`verify-subagent-settle.tsx`、`verify-team-dashboard.tsx`、`verify-session-cost.tsx`、`verify-claude-activity.ts`、`verify-activity-store.ts`、`verify-background-extraction.ts`、`verify-message-compat.mjs`、`verify-subagent-retention.mjs`（`--expose-gc`）を両モードで通過
- 20,000ケースのランダムな末尾分割入力（空文字列・連続改行・末尾改行・CRLF・Unicode・`max_lines` 1/2/5/160/200）で、`tailSplitLinesRust`と`tailSplitLinesUtf16Rust`の直接出力がTSの`split('\n').slice(-max_lines)`と一致。
- `SubagentActivityStore`のツールID索引を30系列×1,200ステップのランダム列（空ID・重複ID・未定義ID・run切替・reset・未知の結果IDを含む）で索引なしの参照実装と比較し、`toolCalls`が一致。
- `createActivityProjection`のツールMapを12系列×1,500イベントのランダム列（200件超の退避・空ID・未知ID・重複呼び出し・結果・進捗・終了と再開を含む）で旧実装と比較し、公開`subagents`と`rows`が一致。200ツール保持時の`tool.result`更新、`tool.call`追加、`tool.call`＋`tool.result`交互処理を計測。`verify-activity-store.ts`、`verify-activity-ownership.ts`、`verify-claude-activity.ts`、`verify-claude-tasks.ts`、`verify-claude-subagents.ts`、`verify-codex-subagents.ts`、`verify-subagent-stream-batching.tsx`、`verify-subagent-panel-sync.tsx`、`verify-subagent-settle.tsx`、`verify-subagent-failure.ts`、`verify-subagent-failure-read.ts`、`verify-agent-teams.ts`、`verify-agent-teams-compat-0.2.0.ts`、`verify-team-dashboard.tsx`、`verify-session-v3.ts`、`verify-session-cost.tsx`、`verify-projection-golden.ts`、`verify-codex-live-replay.ts`、`verify-claude-replay.ts`、`verify-background-extraction.ts`、`verify-jobs-progress-timeline.ts`、`verify-subagent-description-binding.ts`、`verify-message-compat.mjs`、`verify-subagent-retention.mjs`（`--expose-gc`）、`verify-activity-store-render.tsx`を両モードで通過20,000ツールの順次追加、20,000ツール保持時の20,000回`recordTool`更新・`tool/result`更新を計測。`verify-subagent-stream-batching.tsx`、`verify-subagent-description-binding.ts`、`verify-session-cost.tsx`、`verify-agent-teams.ts`、`verify-session-v3.ts`、`verify-channel-router-lifecycle.ts`、`verify-background-extraction.ts`、`verify-team-dashboard.tsx`、`verify-agent-team-channel.ts`、`verify-claude-subagents.ts`、`verify-codex-subagents.ts`、`verify-dsh-child-transcript.ts`、`verify-subagent-settle.tsx`、`verify-subagent-failure.ts`、`verify-claude-tasks.ts`、`verify-activity-store.ts`、`verify-message-compat.mjs`、`verify-subagent-retention.mjs`（`--expose-gc`）、`verify-agent-teams-compat-0.2.0.ts`を両モードで通過公開`SubagentActivityStore`の大きな`assistant/message` 5ケース（ASCII 1MB、CJK 1MB/2MB、絵文字1MB、混在1MB）と一括settlementもRust有効/無効で一致し、`verify-session-v3.ts`、`verify-subagent-stream-batching.tsx`、`verify-subagent-retention.mjs`、`verify-session-cost.tsx`を両モードで通過。20系列×50ステップのランダム追記・flush列（空・改行なし・CRLF・連続改行・CJK・絵文字・160行超の巨大複数行を含む）でも、`SubagentActivityStore`の`output`と`outputEvents`が旧実装と一致し、`verify-subagent-settle.tsx`、`verify-subagent-description-binding.ts`、`verify-subagent-failure.ts`、`verify-claude-subagents.ts`、`verify-codex-subagents.ts`を両モードで通過
- 5,000ケースのランダムなイベント列（レガシー`assistant/chunk`のtext/reasoning切替・欠落text・非チャンク混在を含む）で、`coalesceReplayEvents`の出力が旧実装と一致し、レガシーチャンクのないケースでは入力配列をそのまま返す。`verify-session-tree.tsx`、`verify-session-tree-generations.ts`を両モードで通過
- 3,000ケースのランダムな非ASCII入力（CJK・絵文字・結合文字・CRLF・単独CR・JS空白・空行・`[status: …]`行を含む）で、`activity_output_tail_lines_utf16`・`activity_file_tail_lines_utf16`・`activity_commit_lines_utf16`・`activity_stream_split_utf16`・`jobs_output_tail_lines_utf16`・`jobs_kernel_output_utf16`・`tail_split_lines_utf16`の直接出力が各UTF-8版と一致。4,000ケースのランダムなGrep出力でRustとTS参考実装の差分0、5,000ケースのランダムなメンション入力でRust有効/無効の出力が一致。`verify-mention-lines.ts`、`verify-mention-providers.tsx`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-claude-subagents.ts`、`verify-codex-subagents.ts`、`verify-claude-activity.ts`、`verify-activity-store.ts`、`verify-activity-ownership.ts`、`verify-jobs-panel.tsx`、`verify-jobs-progress-timeline.ts`、`verify-subagent-settle.tsx`、`verify-subagent-stream-batching.tsx`、`verify-subagent-failure.ts`、`verify-crash-detail.ts`、`verify-subagent-retention.mjs`（`--expose-gc`）を両モードで通過
- 3,000ケースのランダムな破損バッファ（magic散在を含む）と、正常チェーン・途中開始tail・先頭ガベージ＋チェーン・途中切断・空バッファ・非フレーム・マジックのみ・末尾破損チェーンで、公開`resyncFrames`の結果がTS実装と`resyncFramesRust`の直接出力に一致。正常チェーンと128KB〜4MBの病的ケースを計測し、`verify-session-index.mjs`、`verify-session-artifact-cache.mjs`、`verify-migrate-sessions.ts`、`verify-resume-legacy-events.mjs`、`verify-session-preview.ts`をRust有効/無効で通過
- 80,000ケースのランダムな診断入力（ANSI/OSC/CSI/DCS、制御文字、Bearer、既知APIキー、ラベル付き秘密、明示シークレット、ホームパス、4,096文字上限、サロゲート境界、非ASCIIを含む）で、公開`cleanAgentDiagnostic`の出力がTS実装と一致し、Rust有効/無効の両モードで差分0。約17万ケースのASCIIファズでもRustカーネル直接出力がTS実装と一致し、`verify-acp-backend.ts`、`verify-acp-custom-registry.ts`、`verify-acp-followup-queue.ts`、`verify-acp-commands-ux.tsx`を両モードで通過
- 3,000ケースのランダムな診断行（ASCII・CJK・絵文字・結合文字・孤立サロゲートを含む）で、`createStderrRingBuffer.push`の出力が旧UTF-8切り詰め実装と一致。`verify-shutdown-stderr.tsx`、`verify-child-stderr.tsx`、`verify-acp-backend.ts`を両モードで通過
- Claude翻訳器の共有状態をプレーンオブジェクト化し、12,000メッセージ（3,000ターン相当、ツール呼び出しを含む）の合成Claudeトランスクリプトで`replayClaudeTranscript`の速度を確認。`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-claude-catalog.ts`、`verify-claude-load-older.ts`、`verify-claude-session-lifecycle.ts`、`verify-claude-reset.ts`、`verify-claude-subagents.ts`、`verify-session-preview.ts`、`verify-dsh-translate.ts`、`verify-claude-activity.ts`、`verify-claude-tasks.ts`、`verify-claude-task-tools.ts`、`verify-claude-permissions.ts`、`verify-claude-notices.ts`、`verify-claude-images.ts`、`verify-agent-team-channel.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- Claude作業行のフェーズ・行不変時の早期returnとロケール別文言キャッシュを確認。`verify-claude-activity.ts`、`verify-claude-translate.ts`、`verify-claude-replay.ts`、`verify-claude-catalog.ts`、`verify-claude-subagents.ts`、`verify-session-preview.ts`、`verify-subagent-stream-batching.tsx`を両モードで通過
- ランダムなtext_delta分割（先頭空白・改行位置・⏵の有無・長い先頭行・4,096境界・サロゲート・改行なしを含む）で、`activityState`のナレーションが`narrationOf`の逐次走査と同じ結果になることを確認。日本語delta20,000件の連続処理速度を計測し、`verify-claude-translate.ts`、`verify-claude-activity.ts`、`verify-claude-replay.ts`、`verify-claude-live.ts`、`verify-claude-subagents.ts`、`verify-claude-load-older.ts`、`verify-claude-catalog.ts`、`verify-claude-session-lifecycle.ts`、`verify-session-preview.ts`、`verify-subagent-stream-batching.tsx`、`verify-subagent-settle.tsx`、`verify-backend-channel.ts`を両モードで通過
- Claudeプレビューの直線チェーン検証と100プロジェクトディレクトリ走査を計測し、`verify-session-preview.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-claude-load-older.ts`、`verify-claude-catalog.ts`、`verify-claude-reset.ts`、`verify-claude-session-lifecycle.ts`、`verify-claude-subagents.ts`、`verify-claude-detect.ts`、`verify-session-tree.tsx`、`verify-session-v3.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- 各メッセージ本文100文字の直線チェーン10,000メッセージの合成Claudeトランスクリプトで`previewClaudeSession`を計測。`verify-session-preview.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-claude-load-older.ts`、`verify-claude-catalog.ts`、`verify-claude-reset.ts`、`verify-claude-session-lifecycle.ts`、`verify-claude-subagents.ts`、`verify-agent-event-invariants.ts`、`verify-session-v3.ts`を両モードで通過
- Claudeリプレイのassistant・サブエージェントレーン変換を1パス化し、直線チェーン10,000メッセージで`previewClaudeSession`の速度を確認。`verify-session-preview.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-claude-load-older.ts`、`verify-claude-catalog.ts`、`verify-claude-reset.ts`、`verify-claude-session-lifecycle.ts`、`verify-claude-subagents.ts`、`verify-agent-event-invariants.ts`、`verify-session-v3.ts`を両モードで通過
- Claude翻訳のイベント構築を明示フィールド化し、直線チェーン10,000メッセージで`previewClaudeSession`の速度を確認。`verify-claude-translate.ts`、`verify-claude-live.ts`、`verify-claude-replay.ts`、`verify-claude-load-older.ts`、`verify-claude-reset.ts`、`verify-claude-session-lifecycle.ts`、`verify-claude-subagents.ts`、`verify-claude-tasks.ts`、`verify-claude-task-tools.ts`、`verify-claude-activity.ts`、`verify-claude-permissions.ts`、`verify-claude-notices.ts`、`verify-claude-images.ts`、`verify-claude-controls.tsx`、`verify-session-preview.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- 10,000メッセージ・5,000ターンの合成Claudeトランスクリプトで`previewClaudeSession`の速度を確認し、`narrationOf`・`toolResultText`の変更を`replayClaudeTranscript`で計測。`verify-session-preview.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-claude-catalog.ts`、`verify-claude-load-older.ts`、`verify-claude-subagents.ts`、`verify-claude-reset.ts`、`verify-claude-session-lifecycle.ts`、`verify-dsh-translate.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- 10,000回の管理セッション台帳読み取りと20,000ターンのCodex turn記録退避を計測。`verify-agent-view.mjs`、`verify-agent-view-ui.tsx`、`verify-workspace-session-delete.ts`、`verify-codex-catalog-history.ts`、`verify-codex-live-replay.ts`、`verify-codex-subagents.ts`、`verify-codex-translate.ts`、`verify-session-preview.ts`、`verify-agent-event-invariants.ts`、`verify-session-v3.ts`を両モードで通過
- `verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-claude-subagents.ts`、`verify-claude-load-older.ts`、`verify-agent-event-invariants.ts`（Rust有効と`DSH_TUI_SESSION_RUST=0`）
- `verify-session-preview.ts`、`verify-session-browser.mjs`、`verify-session-tree.tsx`、`verify-session-search.tsx`、`verify-plugin-command-output.mjs`（Rust有効と`DSH_TUI_SESSION_RUST=0`）
- `verify-claude-replay.ts`、`verify-agent-event-invariants.ts`、`verify-claude-subagents.ts`、`verify-claude-load-older.ts`、`verify-session-tree.tsx`、`verify-session-preview.ts`、`verify-session-browser.mjs`、`verify-session-search.tsx`、`verify-markdown-render.tsx`（Rust有効と`DSH_TUI_SESSION_RUST=0`）
- 30,000ケースのランダムな長文入力（日本語・絵文字・結合文字・空白・制御文字・小数/0/巨大な上限を含む）で、`preview`のRust有効/無効の公開出力差分0
- 5,000ターン・30,000イベントの合成ログで`extractEntries`と`buildSessionTree`の速度を確認し、45,000イベント・5,000ターンの合成履歴再生で`DSH_TUI_DEBUG`無効時の`projectHistorySlice`を計測。`apply`呼び出し間の`DSH_TUI_DEBUG`切り替えでログの有無が切り替わることを確認。`verify-session-tree.tsx`、`verify-session-tree-generations.ts`、`verify-dsh-translate.ts`、`verify-projection-golden.ts`、`verify-session-v3.ts`、`verify-channel-ui.ts`、`verify-adapter-channel.ts`、`verify-adapter-channel-conformance.ts`、`verify-session-preview.ts`、`verify-message-compat.mjs`を両モードで通過
- 5,000ターン・30,000イベント（15,000エントリ）の合成ログで`extractEntries`・`buildSessionTree`のエントリ直接構築・チャンクなしログのSet生成省略・短い`preview`高速路を計測。`verify-session-tree.tsx`、`verify-session-tree-generations.ts`、`verify-searchbox-windowing.tsx`、`verify-adapter-channel.ts`、`verify-backend-channel.ts`、`verify-channel-ui.ts`、`verify-session-v3.ts`、`verify-dsh-translate.ts`、`verify-agent-view-ui.tsx`、`verify-empty-session-persistence.ts`、`verify-hover-details.tsx`、`verify-message-compat.mjs`、`verify-session-browser.mjs`、`verify-transcript-preview-retention.mjs`（`--expose-gc`）、`verify-resume-legacy-events.mjs`を両モードで通過
- 15,000エントリの平坦化ツリーで`filterTree`のdefault＋空検索・all＋検索・user-only・no-toolsを計測し、可視ノード列が旧実装と一致。`verify-session-tree.tsx`、`verify-session-tree-generations.ts`、`verify-channel-ui.ts`、`verify-adapter-channel.ts`、`verify-backend-channel.ts`、`verify-session-v3.ts`、`verify-empty-session-persistence.ts`、`verify-hover-details.tsx`、`verify-searchbox-windowing.tsx`、`verify-dsh-translate.ts`を両モードで通過
- 15,000エントリの平坦化ツリーで`nearestVisibleIndex`の可視ターゲット直接走査を計測。`verify-session-tree.tsx`、`verify-session-tree-generations.ts`、`verify-searchbox-windowing.tsx`、`verify-channel-ui.ts`、`verify-session-v3.ts`、`verify-agent-event-invariants.ts`を両モードで通過
- レガシーdeltaの累積・重複・重なり・4,096文字超・ライブdelta混在・サロゲートペアをローカル検証し、10万件の重複しないdeltaで`projectHistorySlice`の速度を確認。30系列×400ステップのランダムdelta列（空・同値・短縮・累積・重なり・4,096文字超・サロゲート含む）と40系列×400ステップの重なり重視ランダム列、30系列×300ステップの可変長delta列（1〜1,400文字・累積・重なりを含む）で、64文字基準の倍々拡張キャッシュとコード単位重なり探索の最終テキストが4,096文字キャッシュの参考実装と一致することを確認。`verify-assistant-text-dedup.ts`、`verify-session-v3.ts`、`verify-backend-channel.ts`、`verify-agent-event-invariants.ts`、`verify-tps-backfill.ts`、`verify-thinking-tokens.tsx`、`verify-codex-live-replay.ts`、`verify-claude-replay.ts`、`verify-dsh-translate.ts`、`verify-session-preview.ts`、`verify-tool-live-output.tsx`、`verify-copy-command.ts`、`verify-projection-golden.ts`、`verify-channel-ui.ts`を両モードで通過
- 45,000イベント・5,000ターンの合成履歴再生で投影器のテキスト結合・選択添付復元・長いASCIIトークン推定を計測。`verify-projection-golden.ts`、`verify-dsh-translate.ts`、`verify-session-v3.ts`、`verify-channel-ui.ts`、`verify-usage-event.ts`、`verify-usage-turn-summary.ts`、`verify-message-compat.mjs`、`verify-attached-context.tsx`、`verify-ide-channel.tsx`、`verify-session-preview.ts`を両モードで通過
- 45,000イベント・5,000ターンの合成履歴再生で投影器の行ダーティ記録・assistantブロック1パス化・内部ターン終了の環境変数読み取り省略・短い`preview`高速路を計測。`verify-agent-event-invariants.ts`、`verify-session-v3.ts`、`verify-projection-golden.ts`、`verify-assistant-text-dedup.ts`、`verify-dsh-translate.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-codex-live-replay.ts`、`verify-session-preview.ts`、`verify-channel-ui.ts`、`verify-tool-live-output.tsx`、`verify-activity-store.ts`、`verify-subagent-settle.tsx`、`verify-tps-backfill.ts`、`verify-thinking-tokens.tsx`、`verify-session-cost.tsx`、`verify-copy-command.ts`、`verify-activity-store-render.tsx`を両モードで通過
- 20,000ケースのランダムな128文字以下の`preview`入力（ASCII・CJK・絵文字・タブ・CR/LF・Unicode空白・5〜160の上限を含む）で旧実装と出力差分0。`verify-agent-event-invariants.ts`、`verify-session-v3.ts`、`verify-projection-golden.ts`、`verify-assistant-text-dedup.ts`、`verify-dsh-translate.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-codex-live-replay.ts`、`verify-session-preview.ts`、`verify-channel-ui.ts`、`verify-tool-live-output.tsx`、`verify-activity-store.ts`、`verify-subagent-settle.tsx`、`verify-subagent-stream-batching.tsx`、`verify-tps-backfill.ts`、`verify-thinking-tokens.tsx`、`verify-session-cost.tsx`、`verify-copy-command.ts`、`verify-activity-store-render.tsx`、`verify-session-tree.tsx`を両モードで通過
- 45,000イベント・5,000ターンの合成履歴再生で投影器の`stepKey`1回生成・非数値アンカーでの`String(seq)`省略・空`turnFailedAttempts`クリア省略を計測。`verify-agent-event-invariants.ts`、`verify-session-v3.ts`、`verify-projection-golden.ts`、`verify-assistant-text-dedup.ts`、`verify-dsh-translate.ts`、`verify-claude-replay.ts`、`verify-claude-translate.ts`、`verify-codex-live-replay.ts`、`verify-session-preview.ts`、`verify-channel-ui.ts`、`verify-tool-live-output.tsx`、`verify-activity-store.ts`、`verify-subagent-settle.tsx`、`verify-tps-backfill.ts`、`verify-thinking-tokens.tsx`、`verify-session-cost.tsx`、`verify-copy-command.ts`、`verify-activity-store-render.tsx`を両モードで通過
- 45,000イベント・5,000ターンの合成履歴再生で、行配列のダーティリビジョンを非列挙シンボルプロパティ、行オブジェクトをWeakMapで記録する方式の速度を計測。`verify-agent-event-invariants.ts`、`verify-session-v3.ts`、`verify-projection-golden.ts`、`verify-dsh-translate.ts`、`verify-channel-ui.ts`、`verify-tool-live-output.tsx`、`verify-activity-store-render.tsx`、`verify-session-cost.tsx`、`verify-claude-replay.ts`、`verify-codex-live-replay.ts`、`verify-copy-command.ts`、`verify-assistant-text-dedup.ts`を両モードで通過
- 45,000イベント・5,000ターンの合成履歴再生で、assistant行索引の`turn`・`step`数値2段Map化による速度を計測。`verify-agent-event-invariants.ts`、`verify-session-v3.ts`、`verify-projection-golden.ts`、`verify-dsh-translate.ts`、`verify-channel-ui.ts`、`verify-tool-live-output.tsx`、`verify-activity-store-render.tsx`、`verify-session-cost.tsx`、`verify-claude-replay.ts`、`verify-codex-live-replay.ts`、`verify-copy-command.ts`、`verify-assistant-text-dedup.ts`を両モードで通過
- 8,000ケースのランダムな`preview`・`previewIndented`入力（ASCII・CJK・絵文字・結合文字・孤立サロゲート・空白あり/なし・改行・CR/LF/CRLF・8,192文字以上・512/1,024文字境界・上限0〜400の整数、負値・小数・NaN・Infinityを含む）で旧実装と出力差分0。500ケースのセッションツリー入力で`extractEntries`のプレビューが旧実装と一致し、`verify-transcript-preview-retention.mjs`（`--expose-gc`）、`verify-session-preview.ts`、`verify-session-tree.tsx`、`verify-session-tree-generations.ts`を両モードで通過
- 8,000ケースのランダムな`previewIndented`入力（ASCII・CJK・絵文字・結合文字・孤立サロゲート・CR/LF/CRLF・各種JS空白・1,024文字以上・上限0〜400の整数、負値・小数・NaN・Infinityを含む）で旧実装と出力差分0。`verify-transcript-preview-retention.mjs`（`--expose-gc`）、`verify-session-preview.ts`、`verify-session-browser.mjs`、`verify-claude-replay.ts`、`verify-codex-chat.tsx`を両モードで通過。500ケースのセッションツリー入力で`extractEntries`のプレビューが旧実装と一致し、`verify-session-preview.ts`、`verify-session-browser.mjs`、`verify-session-tree.tsx`、`verify-session-tree-generations.ts`、`verify-session-search.tsx`、`verify-claude-replay.ts`、`verify-trace-projection.mjs`を両モードで通過
- 5,000ケースのランダムなイベント列（`turn.start`、`tool.call`/`tool.result`の`parentCallId`違い・重複callId、`user.message`のsource、`assistant.message`のcanonicalとblocks、limit 1〜20、`hasEarlier` true/falseを含む）で、`sessionPreview`のeventsとhasEarlierが旧実装と一致。`verify-session-preview.ts`、`verify-session-browser.mjs`、`verify-claude-catalog.ts`、`verify-codex-catalog-history.ts`を両モードで通過
- 4,000ケースのランダムな長文入力（日本語・絵文字・結合文字・空白・制御文字を含む）で、`previewFlatPrefixRust`の結果がTSの空白畳み込み結果の先頭と一致する
- 25,000ケース以上のランダムバッファ（8〜1,024文字のRust経路と範囲外、ANSI/制御文字・CJK・漢字直後の英語散文・文境界のバリエーション・サロゲート・U+094D・長文を含む）で、`extractNarration`のRust有効/無効の公開出力差分0。Rustカーネル直接呼び出しもTS実装と一致
- 6,000ケースのランダムな`detailFor`入力（CSI/OSC開始・入り組んだESC/CSI/OSCの並び・制御文字・CJK・絵文字・結合文字・U+094D・空/空白のみの値・複数候補フィールド・上限0〜Infinity/NaN）で、Rust有効/無効いずれの公開出力も旧実装のTS参考実装と一致
- 10,000ケースのランダム入力で、`detailFor`の公開出力がTS実装と一致。`shorten`と`cutToWidth`のRust/TS差分12,155出力で0差分
- 8,000ケースのランダムな`sanitizeFragment`入力（ANSI OSC/CSI・制御文字・日本語・絵文字・結合文字・前後/連続スペースを含む）で、未変更高速路を含むRust出力とTS実装の差分0
- 4,000ケースのランダムな検索スニペット入力（ANSI・日本語・絵文字・結合文字・ハイライト範囲を含む）で、バイナリ入出力を経由する`sanitizeHighlightedSnippet`のRust直接出力とTS実装の差分0
- `verify-claude-activity.ts`、`verify-activity-store.ts`、`verify-activity-ownership.ts`、`verify-product-migration.ts`、`verify-resume-legacy-events.mjs`（Rust有効と`DSH_TUI_SESSION_RUST=0`）
- 5,000ケースのランダムな非ASCII入力（CJK・絵文字・結合文字・孤立サロゲートを含む）で、`estimateTokensFraction`のRustとTSの出力差分0
- 30,000ケースのランダムな複数行入力（CRLF・単独CR・進捗上書き・JS空白・空行・長大行・`max_lines` 1/2/7/30/100・孤立サロゲートを含む）で、`activityOutputTailLinesRust`と`activityFileTailLinesRust`のRust直接出力がTS実装と一致（孤立サロゲートはTSフォールバック）
- 20,000ケースのランダムなsubagent確定テキスト（`max_events` 1/2/5/160/200、`max_chars` 1/5/20/399/400/401、サロゲート境界、空行・CR/LF・Unicodeを含む）で、`activityCommitLinesRust`の直接出力がTS実装と一致（孤立サロゲートはTSフォールバック）。公開activity projectionへ約109万文字級の通常行・長行・空白行・CRLF・Unicodeを流したsubagent出力もRust有効/無効で一致
- 10,000ケースのランダムな非ASCII出力（CJK・絵文字・CRLF・単独CR進捗・空行・JS空白・`[status: …]`行・500文字超行・サロゲート境界を含む）で、`activityOutputTailLinesRust`・`activityFileTailLinesRust`・`activityCommitLinesRust`のUTF-16LE経路がTS実装と一致し、`verify-activity-store.ts`、`verify-activity-ownership.ts`、`verify-claude-activity.ts`、`verify-claude-tasks.ts`、`verify-subagent-stream-batching.tsx`、`verify-jobs-panel.tsx`を両モードで通過
- 200ステップのランダムなストリーミング入力（高密度行・空行・CRLF・400文字超・400文字境界の絵文字・サロゲート境界・改行なし・末尾改行・kind切替を含む）で、公開activity projectionの出力・`outputEvents`・時刻呼び出し回数が旧TS逐次実装と一致し、Rust有効/無効でも一致。4,000ケースのランダム行で`activityCommitLinesRust`のキャップがTS実装と一致し、`verify-activity-store.ts`、`verify-activity-ownership.ts`、`verify-claude-activity.ts`、`verify-subagent-stream-batching.tsx`、`verify-claude-subagents.ts`、`verify-codex-subagents.ts`、`verify-dsh-child-transcript.ts`、`verify-subagent-failure.ts`、`verify-agent-teams.ts`、`verify-subagent-retention.mjs`を両モードで通過
- 300シーケンス（各120イベント）のランダムなサブエージェントイベント列（`assistant.delta`のtext/reasoning、`assistant.attempt.start`、`assistant.message`、`subagent.progress`、`tool.call`/`tool.result`、改行・CRLF・CJKを含む）で、各イベント適用後に`output`が`outputEvents`のテキスト列と一致。`verify-activity-store.ts`、`verify-activity-ownership.ts`、`verify-claude-activity.ts`、`verify-subagent-stream-batching.tsx`、`verify-subagent-settle.tsx`、`verify-claude-subagents.ts`、`verify-codex-subagents.ts`、`verify-session-v3.ts`、`verify-subagent-retention.mjs`（`--expose-gc`）を両モードで通過
- 160行保持・200ツール保持のサブエージェントに10,000回のdeltaを適用し、旧スナップショットの出力行・ツール呼び出しが後続のdelta・ツール結果・終了で変化しないことと速度を確認。`verify-activity-store.ts`、`verify-activity-store-render.tsx`、`verify-activity-ownership.ts`、`verify-claude-activity.ts`、`verify-claude-tasks.ts`、`verify-claude-subagents.ts`、`verify-codex-subagents.ts`、`verify-subagent-stream-batching.tsx`、`verify-subagent-panel-sync.tsx`、`verify-subagent-settle.tsx`、`verify-subagent-failure.ts`、`verify-subagent-failure-read.ts`、`verify-subagent-retention.mjs`（`--expose-gc`）、`verify-agent-teams.ts`、`verify-agent-teams-compat-0.2.0.ts`、`verify-team-dashboard.tsx`、`verify-side-panel-scroll-paint.tsx`、`verify-session-v3.ts`を両モードで通過
- 100サブエージェント（ツール200件を含む1件へ10,000回のdelta）で一覧公開の増分更新と旧スナップショット不変性を確認。`verify-claude-subagents.ts`、`verify-codex-subagents.ts`、`verify-subagent-settle.tsx`、`verify-subagent-stream-batching.tsx`、`verify-subagent-panel-sync.tsx`、`verify-subagent-description-binding.ts`、`verify-subagent-model-route.tsx`、`verify-subagent-failure.ts`、`verify-subagent-failure-read.ts`、`verify-claude-activity.ts`、`verify-subagent-retention.mjs`（`--expose-gc`）を両モードで通過
- 40ジョブ・各30出力行保持で1万回の進捗更新・出力追記を計測し、旧スナップショットの出力・進捗が後続更新で変化しないことと空行・CRLF・末尾空白・30行切り詰めを確認。`verify-background-extraction.ts`、`verify-jobs-progress-timeline.ts`、`verify-jobs-panel.tsx`、`verify-jobs-side-panel.tsx`、`verify-jobs-transcript-group.tsx`、`verify-claude-tasks.ts`、`verify-codex-advanced.ts`、`verify-claude-task-tools.ts`、`verify-subagent-stream-batching.tsx`、`verify-claude-activity.ts`、`verify-subagent-retention.mjs`（`--expose-gc`）を両モードで通過
- 100,000件のseq付き`assistant.delta`で`createAgentTrajectorySource`の速度を確認。`verify-trajectory-agent-fold.tsx`、`verify-trajectory-source-states.tsx`、`verify-trajectory-panel.tsx`、`verify-trajectory-xl.tsx`、`verify-trace-projection.mjs`、`verify-trace-inspector-paging.tsx`、`verify-trace-scene.tsx`を両モードで通過
- 5,000セッションの合成一覧で部分通知の通知間隔・行数と最終結果を確認し、`verify-session-list-snapshot.mjs`、`verify-session-index.mjs`、`verify-session-artifact-cache.mjs`、`verify-session-emptiness.ts`、`verify-session-supervisor.tsx`、`verify-workspace-session-delete.ts`、`verify-backend-list-snapshot.ts`、`verify-session-model-recovery.ts`、`verify-session-preview.ts`を両モードで通過
- 12,000ケースのランダムなストリーミング分割入力（CJK・絵文字・CRLF・空行・500文字超行・`max_lines` 3/10/160・`max_chars` 5/40/400を含む）で、`activityStreamSplitRust`のUTF-16LE経路がTS実装と一致。公開activity projectionの非ASCII高密度6ステップも両モードで一致し、`verify-activity-store.ts`、`verify-activity-ownership.ts`、`verify-claude-activity.ts`、`verify-claude-tasks.ts`、`verify-subagent-stream-batching.tsx`を両モードで通過
- `verify-plugin-messages.ts`を通過し、5購読者へ262,144文字を配信した結果、5購読者が同じfreeze済み封筒を受け取ることを確認
- 5購読者の同期リスナー配信を交互計測し、`verify-plugin-messages.ts`を両モードで通過。未解決Promiseを返すリスナーが1,500msでタイムアウトし、警告後に購読が解除されて後続イベントが届かないことを確認
- `verify-claude-replay.ts`、`verify-claude-subagents.ts`、`verify-plugin-messages.ts`、`verify-mention-lines.ts`、`verify-ide-channel.tsx`を両モードで通過
- 25,000ケースのランダムなジョブ出力入力（CR/LF・単独CR・JS空白・空行・`[status: …]`行・長い1行・8,192文字境界を含む）で、`jobs_output_tail_lines`と`jobs_kernel_output`のRust直接出力がTS実装と一致
- 12,000ケースのランダムな非ASCIIジョブ出力入力（CJK・絵文字・CR/LF・単独CR・JS空白・空行・`[status: …]`行・300文字超行を含む）で、`jobsOutputTailLinesRust`と`jobsKernelOutputRust`のUTF-16LE経路がTS実装と一致し、`verify-jobs-progress-timeline.ts`、`verify-jobs-panel.tsx`、`verify-jobs-side-panel.tsx`、`verify-jobs-transcript-group.tsx`を両モードで通過
- 連続チャンク5,000系列と公開`BackgroundJobStore` 200ステップ（多重チャンク、チャネル、ギャップ、lossy、8KB境界、長い単一行、孤立サロゲートを含む）で、Rust有効/無効の出力・タイムライン・カーソル差分0
- `verify-jobs-progress-timeline.ts`、`verify-jobs-panel.tsx`、`verify-jobs-side-panel.tsx`、`verify-jobs-transcript-group.tsx`、`verify-background-extraction.ts`（Rust有効と`DSH_TUI_SESSION_RUST=0`）
- `verify-cjk-token-estimate.ts`、`verify-tps-backfill.ts`、`verify-usage-event.ts`、`verify-usage-turn-summary.ts`、`verify-activity-store.ts`、`verify-activity-ownership.ts`、`verify-claude-activity.ts`、`verify-goal-budget.tsx`（Rust有効と`DSH_TUI_SESSION_RUST=0`）
- `verify-trace-projection.mjs`、`verify-trace-inspector-paging.tsx`、`verify-trajectory-panel.tsx`、`verify-trajectory-xl.tsx`、`verify-trace-scene.tsx`、`verify-transcript-preview-retention.mjs`（`--expose-gc`）、`verify-session-tree.tsx`、`verify-session-browser.mjs`、`verify-session-preview.ts`、`verify-plugin-command-output.mjs`、`verify-session-search.tsx`、`verify-codex-chat.tsx`（Rust有効と`DSH_TUI_SESSION_RUST=0`）
- 2,000ケースのランダム入力（ASCII・日本語・句読点・絵文字・結合文字・予算境界を含む）で、`truncateWidth`、`tailWidth`、`truncateMiddle`、trajectory側`truncateWidth`のRustとTSの出力差分0
- 2,500ケースのランダム入力（改行・連続空白・日本語・絵文字・結合文字・予算境界を含む）で、`wrapWidth`のRustとTSの出力差分0
- 2,500ケースのランダム入力（空白・パス区切り・日本語・絵文字・結合文字・予算境界を含む）で、`wrapPathWidth`のRustとTSの出力差分0
- 12,000ケース以上のランダムな相対パス（ASCII・日本語・全角記号・空セグメント・絵文字・結合文字・予算境界を含む）で、`truncate_relative_safe_utf16`とTS版`truncateRelative`の出力差分0
- `node --import tsx/esm scripts/verify-activity-store.ts`、`node --import tsx/esm scripts/verify-activity-ownership.ts`、`node --import tsx/esm scripts/verify-claude-activity.ts`（Rust有効と`DSH_TUI_SESSION_RUST=0`）
- `verify-plugin-command-output.mjs`、`verify-plugin-toast.tsx`、`verify-plugin-completions.ts`、`verify-present-card.tsx`、`verify-goal-budget.tsx`、`verify-session-search.tsx`、`verify-codex-chat.tsx`、`verify-plugin-negotiation.ts`（Rust有効と`DSH_TUI_SESSION_RUST=0`）
- `node --import tsx/esm scripts/verify-session-preview.ts`
- `node --import tsx/esm scripts/verify-markdown-render.tsx`
- `node --import tsx/esm scripts/verify-markdown-token-coverage.ts`
- `node --import tsx/esm scripts/verify-markdown-filelink-ansi.ts`
- `node --import tsx/esm scripts/verify-osc8-sanitize.tsx`
- `node --import tsx/esm scripts/verify-markdown-batch-d.tsx`
- `DSH_TUI_MARKDOWN_RUST=0 node --import tsx/esm scripts/verify-markdown-render.tsx`
- `DSH_TUI_MARKDOWN_RUST=0`で`verify-markdown-render`、`verify-markdown-token-coverage`、`verify-markdown-filelink-ansi`、`verify-markdown-batch-d`、`verify-markdown-typed-decoration`、`verify-markdown-codebox-performance`、`verify-streaming-markdown-blocks`、`verify-streaming-markdown-spacing`を`DSH_TUI_LANG=en`で実行
- 300件のランダムなMarkdown文書で、変更前後（`stripPromptXMLTags`高速パス・ハイパーリンク判定キャッシュ・`renderListItem`の配列結合）の`applyMarkdown`と`stripPromptXMLTags`の出力差分0
- `verify-string-perf-equivalence.ts`、`verify-session-search.tsx`、`verify-session-preview.ts`、`verify-claude-activity.ts`をRust有効と`DSH_TUI_*_RUST=0`の両方で実行
- 19件のXMLタグ入力と481件のANSI入力で、RustとTSの出力差分0
- termio Parserは49ケース（SGR・CSI・OSC・ESC・BEL・ストリーミング・リセット）、1500件のランダム入力、Unicode 132ケースで、RustとTSのアクション・style・inLink・linkUrlの差分0
- `node --import tsx/esm scripts/verify-string-perf-equivalence.ts`（Rust経路と`DSH_TUI_WIDTH_RUST=0`）
- `verify-text-measure-cache.ts`、`verify-cjk-truncate.tsx`、`verify-session-search.tsx`、`verify-markdown-render.tsx`、`verify-markdown-filelink-ansi.ts`（Rust有効と`DSH_TUI_WIDTH_RUST=0`／`DSH_TUI_SESSION_RUST=0`）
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

## 完全なる置き換えマップ

2026-12-31時点の対応関係を示す。状態は`Rust`（実行時にRust/WASMまたはネイティブRustを使う）、`一部`（高負荷・純粋処理だけRust化し、状態管理・I/O・境界処理はTS）、`TS`（TS/JS実装のみ）の3種。TSフォールバックはWASM未検出、`DSH_TUI_*_RUST=0`、未対応入力を担当する。参考値として、`src/`のTS/TSX/JSは291,347行、`rust/src`と`rust/crates`の自前Rustは15,956行で、単純行数比は全体5.2%、TUI描画層を除く非TUI領域8.3%。

### 描画・端末基盤

| 領域 | 現在の実装 | Rust側 | TS側・フォールバック | 状態 |
| --- | --- | --- | --- | --- |
| Sixel画像 | `src/ink/sixel-codec.ts`がsharpでリサイズ・合成したRGBAを渡す | `rust/src/main.rs`／`dsh-tui-image`の量子化・透明マスク・Sixelエンコード | sharpのリサイズ、従来のsharpパレット量子化＋`sixel`パッケージ | Rust |
| BMP/DIB→PNG | `src/utils/bmp.ts` | `dsh-tui-bmp` | `bmp.ts`のTS実装 | Rust |
| LaTeX数式 | `src/terminal-utils/latex.ts` | `dsh-tui-math` | `latex.ts`のTS実装 | Rust |
| Markdown前処理・ANSIラン | `src/terminal-utils/markdown.ts`、`syntaxRuns.ts`、`markdown-rust.ts` | `dsh-tui-markdown`のプロンプトXMLタグ除去（分析タグ開始時のみ、静的パターンの線形走査）・ANSI SGRラン解析（UTF-16LEオフセットのスパン返却、旧JSONフォールバック） | `marked`による字句解析、`cli-highlight`／`highlight.js`のハイライト、テーマ・リンク・数式レンダラー、Markdown拡張トークナイザ、分析タグ開始を含まない`<`含有テキストのTS正規表現、ANSI解析のTSフォールバック | 一部 |
| ANSI解析・端末入力 | `src/ink/Ansi.tsx`、`output.ts`、`screen.ts`、`wrapAnsi.ts`、`parse-keypress.ts`、`termio/tokenize.ts`、`termio/parser.ts` | `dsh-tui-ansi`のトークナイズ、グラフェム分割、ANSIテキスト解析、termio Parserアクション生成、入力トークナイザ、ESC系キー解析 | `parseMultipleKeypresses`の状態管理、単一文字の非ESC高速経路、`wrapAnsi`のストリーミング用スロット、TSフォールバック | 一部 |
| 表示幅・切り詰め・折返し | `src/ink/stringWidth.ts`、`truncateToWidth.ts`、`wrap-text.ts`、`src/utils/{sliceAnsi.ts,truncateMiddle.ts}`、`src/sessions/format.ts`、`src/trajectory/format.ts` | `dsh-tui-width`／`dsh-tui-text`／`dsh-tui-ansi`の幅計算、切り詰め、末尾・先頭・中央省略の安全切り詰め、相対パスの省略切り詰め、安全文字列の`wrapWidth`／`wrapPathWidth`折返し、ANSIスライス、ANSI付き折返し | `Intl.Segmenter`、孤立サロゲート、U+094D、絵文字・結合文字・補助平面文字や安全文字集合外を含む切り詰め・折返し、短いASCIIのTSフォールバック | 一部 |
| テキスト差分 | `src/utils/diff-rust.ts`、差分表示コンポーネント | `dsh-tui-diff`の`diffLines`、`diffWords`、`structuredPatch`、`parsePatch` | `diff`パッケージ | Rust |
| Yogaレイアウト | `src/native-ts/yoga-layout/wasm.ts`、`src/ink/layout/yoga.ts` | `dsh-tui-yoga`＋`rust/vendor/yoga-layout-rs` | `src/native-ts/yoga-layout/index.ts`のTS実装 | Rust |
| TUI描画・状態 | `src/ink`、`src/components`、`src/screens`、`src/theme.ts`、`src/i18n.ts`、`src/tips.ts`、`src/tuiDisplayPrefs.ts` | 上記の描画プリミティブのみ | React/Inkのツリー更新、入力、画面状態、テーマ、i18n、表示設定 | TS |

### セッション・バックエンド

| 領域 | 現在の実装 | Rust側 | TS側・フォールバック | 状態 |
| --- | --- | --- | --- | --- |
| セッションログ・digest・一覧・復旧 | `src/dsh-adapter/compat/sessionLog.ts`、`sessions/{frames.ts,frames-rust.ts,digest.ts,list.ts,store.ts,recovery.ts}`、`src/sessions/*` | 断片化した末尾窓のフレーム再同期（`zstd_resync_frames`、失敗候補を`HashSet`でメモ化） | Node nativeのzstd伸長、ファイルI/O、JSONLの逐次解析、パック済み行展開、予算・inherited prefix skip、タイトル・ヘッダ走査、通常フレーム走査、magicのネイティブ検索、正常チェーンの再同期、探索前の`existsSync`によるENOENT例外回避、索引・復旧・一覧・ソート | 一部 |
| Codexロールアウト | `src/backends/codex/rollout-preview.ts`、`src/backends/codex/translate/items.ts` | なし | JSONLの逐次解析、対応subsetのturn/item投影、非対応形式・ファイル探索・I/O、アンカー管理のリング退避、プレビュー専用コンテキストのアンカー追跡省略、非圧縮本文の`stat`＋`readFile`読込、ターン内itemのID索引、共有空配列`arr`、`itemEvents`の出力先配列再利用、画像配列の直接push、ユーザーメッセージ内容の1パス抽出、reasoning集合の遅延生成、質問返信判定の早期拒否、アイテムイベントの明示フィールド構築、`replayTurns`の無効フェーズ呼び出し省略 | TS |
| Claudeトランスクリプト | `src/backends/claude/transcript-file.ts`、`older-history.ts`、`preview.ts`、`replay.ts`、`handback-rust.ts`、`grep-rust.ts` | サブエージェントhand-back結果のusage抽出・レポート整形（`claude_parse_hand_back`は256文字以上ASCII、`claude_parse_hand_back_utf16`は512文字以上非ASCII）、Grep結果のファイル別解析（`parse_grep_matches`、512文字以上） | JSONL解析、uuidチェーン、olderスライス、previewチェーン検証、葉・表示集合・omittedの中間配列削減、直線チェーンの1パス判定と索引Map省略、プロジェクト探索の`throwIfNoEntry:false`、省略履歴判定の早期終了、`replay.ts`、assistant・レーン本文ブロックの1パス走査、リプレイからの`translateAssistantBody`・`translateUserRecord`直接呼び出しと共有イベント配列への追記、翻訳イベントの明示フィールド構築と`<bash-stdout>`接頭チェック、`translate/*`、narrationOfの先頭文字判定、toolResultTextの単一ブロック高速路、liveセッション、短いhand-back結果、短いGrep結果、非対応入力 | 一部 |
| 他エージェント移行 | `src/dsh-adapter/migrate/adapters/*.parse.ts`、`omp.ts`、`src/dsh-adapter/migrate/parse/*`、`src/backends/shared/jsonl.ts`、`sessionize.ts` | なし | Claude/Codex/OMP/Zcode/Grokの履歴解析、ソース探索・スキャン・I/O、JSONLの逐次解析、行頭が`{`の行での空行判定省略、ツール結果の上限切り詰め、OMPの逐次行走査、タイトル正規化の先頭走査、DSH SDK書き込み | TS |
| Codex app-server RPC | `src/backends/codex/rpc/transport.ts`、`src/backends/codex/rpc/*` | なし | stdout/stderr行分割（空部分文字列の連結と余分なスライスを省略）と上限超過通知、JSON-RPCメッセージ解釈、単一通知リスナー・直接sink配送の高速路、トランスポート、セッション、翻訳 | TS |
| Claude/Codex/ACP変換・セッション | `src/backends/claude/{replay.ts,activity.ts,process.ts,translate/*,session/*,narration-rust.ts}`、`src/backends/codex/{session/*,translate/*,rpc/client.ts}`、`src/backends/acp/*` | Claudeの先頭行ナレーション抽出（`claude_narration_prefix_utf16`、先頭行1,024コード単位以上）と、ストリーム先頭行の一度きり抽出・最初の改行までの保持 | live/replayイベント翻訳、セッション、RPC、プロセス・ACP RPC行分割（開始位置走査）、ACPツール更新の先頭スライス比較、`toolContentText`の単一ブロック高速路・単一ループ結合、ツール更新フィールドの直接マージ、ACPツール終端索引とメッセージチャンクのattempt再利用、SDK接着、短い先頭行のナレーション、Claude作業行詳細の早期終了整形、Claude作業行の変化なし早期returnとロケール別文言キャッシュ、Claude翻訳器の共有状態プレーンオブジェクト化、attemptのリング退避・ツールMap遅延生成・usage解析遅延、ユーザー分類の1パス化、hand-back索引の必要時走査、ツール結果抽出の配列削減、Codexコマンド表示の先頭行切り出しとラッパー候補判定の高速路、コマンド分類の単一ループ化、コマンド展開の共有と結果側の不要な解析省略、Codex背景タスク出力の増分tail保持、64KiB超deltaのUTF-8直接tail切り出し、チャンク先頭オフセットと`isWellFormed`による孤立サロゲート判定、Codex履歴の増分文字数重み管理、Codex履歴のturn索引・item索引とin-place更新、Codex履歴の先頭オフセット退避と512件ごとの詰め直し、Codex turn記録のMap反復子退避、ライブdeltaの時刻取得1回化 | 一部 |
| バックエンド探索・共有処理 | `src/backends/shared/{cli-discovery.ts,spawn-command.ts,elicitation.ts,channel-tokens.ts,diagnostics.ts,diagnostics-rust.ts,session-wasm.ts}`、`src/dsh-adapter/oauth/*`、`src/dsh-adapter/ide-channel.ts` | `diagnostics_clean_line`による4,096文字上限のASCII診断行整形（64文字以上、ANSI除去・秘密情報とホームパスの秘匿）、`image-size.ts` | CLI探索、シム解決、プロセス起動、探索時の`throwIfNoEntry:false`/`existsSync`によるENOENT例外回避、パッケージ版探索の事前存在確認、OAuth、IDE、トークン管理、短い行・非ASCII・孤立サロゲートの診断整形 | 一部 |
| semver比較・バージョン範囲 | `src/utils/semver-rust.ts`、`src/update.ts`、`src/updateHost.ts` | `kernels.rs`のSemVer優先順位比較 | `valid`／`validRange`／`satisfies`のnode-semverと更新フロー全般 | 一部 |
| 生成プロトコル型 | `src/backends/codex/protocol/generated/*` | なし | 型定義・プロトコル定数（実行時ロジックを持たない境界型） | TS |

### 投影・activity・テキスト処理

| 領域 | 現在の実装 | Rust側 | TS側・フォールバック | 状態 |
| --- | --- | --- | --- | --- |
| trajectory投影 | `src/dsh-adapter/trajectory/projection.ts`、`agent-source.ts`、`aggregate.ts`、`wave.ts`、`src/utils/preview-rust.ts` | preview整形、先頭プレビュー折畳 | from-scratch fold、増分fold（durable seq重複判定の数値Set化）、`agent-source`、aggregate、wave、inspect | 一部 |
| channel projection | `src/channel/projection.ts`、`src/channel/transcript.ts`、`src/channel/overlap-rust.ts`、`src/channel/usage-rust.ts`、`src/channel/sanitize.ts` | レガシー差分の重複併合（512単位以上）、トークン推定、長文previewの打ち切り、indented preview整形（ASCII 1,024文字以上はUTF-8、非ASCIIはUTF-16LE）、サニタイズ補助 | 状態投影本体、イベント処理、行と行配列の一括ダーティ記録（行配列は非列挙シンボルプロパティ、行はWeakMapによるリビジョン保持）、assistantブロックの本文・reasoning・トークン推定の1パス化、assistant行索引の`turn`・`step`数値2段Map化と非数値アンカーでの`String(seq)`省略、空`turnFailedAttempts`クリアの省略、内部ターン終了のデバッグゲート再利用、`textOfBlocks`の単一ブロック高速路、reasoningのループ結合、選択添付の接頭チェック、長いASCII token推定の早期return、20文字以下のASCII判定の文字コード走査、短い整形不要previewの高速路、コマンド出力整形、孤立サロゲートやサロゲート境界を切る上限のindented preview、思考行デバッグログのバッチ単位ゲート、レガシーdeltaの可変容量末尾キャッシュ（通常64文字・必要時倍々で最大4,096文字）とコード単位比較による重なり判定、推論行テキスト置換時の末尾キャッシュ無効化 | 一部 |
| channel activity投影 | `src/channel/activity.ts`、`activity-rust.ts` | 出力末尾行（8,192文字以上）・ファイル末尾行（2,048文字以上）・subagent確定行（64KB以上の密な入力）の末尾逆走査正規化（ASCIIはUTF-8、非ASCIIはUTF-16LE）、高密度ストリーミング行の分割・キャップ（4,096文字以上かつ先頭4,096文字に220改行以上、末尾160行、ASCIIはUTF-8、非ASCIIはUTF-16LE）、トークン推定 | 通常密度の一括`split('\n')`追記、短い追記、長行中心のsubagent確定行、状態を持つsubagent/job投影、サブエージェントツールの挿入順Map管理と表示配列の遅延生成、subagent・ジョブ一覧公開の増分更新、出力行・ツール呼び出しの不変スナップショット、ツール・ジョブ出力配列の変更時スナップショット共有、単一行ジョブ出力の高速路、末尾30行の直接切り出し、タイマー、イベント処理 | 一部 |
| ジョブ出力 | `src/dsh-adapter/jobs.ts`、`jobs-rust.ts` | 末尾行正規化とカーネル出力チャンクの行分割・部分行更新（8,192文字以上の複数行入力、末尾30行、ASCIIはUTF-8、非ASCIIはUTF-16LE） | 単一行高速路、短い入力、状態管理、タイムライン、TSフォールバック | 一部 |
| ライブ出力 | `src/channel/live-output.ts`、`live-output-rust.ts` | 密な改行チャンクの末尾切り詰め（200行・16,384コード単位上限、breaks/dropped更新） | 散文・長行・小入力、通常のTS追記、追記チャンク末尾文字による行数更新、改行なし上限時の改行探索省略、上限切り詰め時の巨大入力参照の切り離し | 一部 |
| サブエージェント出力 | `src/dsh-adapter/subagents.ts`、`src/utils/tail-lines-rust.ts` | 200KB以上で先頭1,024文字に16改行以上ある密行テキストの末尾160行分割（ASCIIはUTF-8、非ASCIIはUTF-16LE）、確定時の一括反映 | 小入力・長行中心・孤立サロゲート、ストリーミング追記（行ごとの増分更新）、160行超の巨大複数行deltaの末尾160行直接構築、状態の単体取得、出力行・ツール呼び出しの不変スナップショット、ツールID→位置索引による`recordTool`・`tool/result`探索、TSフォールバック | 一部 |
| session tree | `src/dsh-adapter/sessionTree.ts`、`channel/session-tree.ts`、`src/utils/preview-rust.ts` | 長文previewの早期打ち切り | `extractEntries`（`textOf`単一ブロック高速路、エントリ更新の直接代入、エントリの明示フィールド構築、チャンクなしログでのSet・Map生成省略、`firstTextOf`のループ走査）、`buildSessionTree`（タイトル・turn・エントリの1パス抽出）、`coalesceReplayEvents`（レガシーチャンクなしは配列複製なし、1パスでチャンク有無を返す）、短い整形不要previewの高速路、`flattenTree`の`activeFirst`配列複製省略、`filterTree`の1パス可視判定・最近可視祖先解決、`nearestVisibleIndex`の可視ターゲット直接走査、`flattenTree`、`filterTree`、バジェット付きツリー読取 | 一部 |
| テキストサニタイズ・検索スニペット | `src/channel/sanitize.ts`、`sanitize-rust.ts`、`src/sessions/format.ts`、`src/dsh-adapter/message-observer.ts` | 単一行サニタイズ（64文字以上）、表示要約の単一パス整形（64文字以上）、セル上限（64文字以上）、複数行ブロック一括処理（512文字以上）、検索スニペット再マップ（ASCII/ANSIは96文字以上、それ以外は128文字以上）、検索スニペットの一括クリップ（64文字以上かつ単一コードポイント・対応絵文字シーケンス・安全な結合記号付きgrapheme）、コマンドレポート（ASCIIは2,048文字以上、非ASCIIは256文字以上で安全文字集合） | 短い入力、`flattenPasteInline`、bidi/不可視文字除去、U+094D・U+3030・U+303D・U+3297・U+3299・U+1F202・U+1F237を含む入力、結合記号許可集合外の複数コードポイントgrapheme、短い・非安全文字のコマンドレポート、TSフォールバック | 一部 |
| working-activity | `src/dsh-adapter/working-activity/status.js`、`status-rust.ts` | `extractNarration`（8〜1,024文字のマーカー付きバッファ）、`sanitizeFragment`（512文字以上、未変更時は`-2`で元文字列を再利用）、`sanitizeFragment`と`shorten`の結合処理（512文字以上・有限正上限、CSIは処理しOSC開始はフォールバック）、`shorten`（全長）、`cutToWidth`（2,048文字以下、印字可能ASCIIは文字数で直接処理）、`estimateTokens`（32K文字以上） | `extractNarration`の短い・長い入力とTSフォールバック、`trimStreamBuffer`、`detailFor`、`ActivityTracker`、phrases/lang | 一部 |
| エージェントビュー | `src/dsh-adapter/{agent-view.ts,channel/agent-view-projection.ts}`、`src/utils/preview-rust.ts` | 高密度長文`oneLine`の空白畳み込み（524,288文字以上、先頭・中央・末尾の各4,096コード単位に768個以上の空白、UTF-16LE） | 履歴fold、バッチ末尾1回の要約・タイトル整形、疎な長文・短い入力・孤立サロゲートの`oneLine`、ライブ増分fold、イベント整形、管理セッション台帳のstampキャッシュ | 一部 |
| channel周辺・セッション一覧 | `src/channel/{transcript.ts,live-output.ts,timeline.ts,questions.ts,usage.ts}`、`src/utils/preview-fast.ts`、`src/sessions/*`、`src/dsh-adapter/sessions/{list.ts,store.ts,recovery.ts}`、`src/dsh-adapter/channel/core/sessions.ts` | transcript preview、長文preview打ち切り、トークン推定 | 状態ストア、タイムライン、質問、ライブ出力、一覧・索引・復旧、ソート、段階的な部分通知間隔とサマリーの単回生成、`copyPreview`の高速な参照切離し、`previewSession`の末尾6件逆走査、`prepareReplayEvents`の遅延配列生成 | 一部 |
| セッション補助（/btw・/recap） | `src/dsh-adapter/{sideQuestion.ts,recap.ts}` | なし | 未解決tool-callは最後のturn/step境界以降のみ、直近履歴はappend-onlyの末尾から12件だけを走査。LLM呼び出しと状態管理はTS | TS |
| メンション解析 | `src/utils/mentions.ts`、`mentions-rust.ts` | 空白境界の`@`トークン・引用・`#L`行範囲の解析（512〜65,536文字で`@`が8個以上、65,536文字超で先頭・中央・末尾の各4,096文字区間に`@`が64個以上） | 疎な長文・小入力、`mentionAtCaret`、TSフォールバック | 一部 |
| 行範囲スライス | `src/utils/line-slice-rust.ts`、`src/dsh-adapter/channel/{mentions.ts,composer-mentions.ts,ide-selection.ts}` | 大きな複数行ファイルからの1-based行範囲抽出（8,192文字以上、先頭1,024文字に改行あり、ASCIIはUTF-8、非ASCIIはUTF-16LE） | 小入力、改行のないデータ、TSフォールバック | 一部 |

### 起動・設定・プラグイン・更新・UI

| 領域 | 現在の実装 | Rust側 | TS側・フォールバック | 状態 |
| --- | --- | --- | --- | --- |
| プラグイン・バックエンド構成 | `src/dsh-adapter/plugin.ts`、`backend-assembly.ts`、`plugins-info.ts`、`plugin-install.ts`、`providerWizard.ts`、`host-dsh.ts`、`host-entry.ts` | なし | マニフェスト・カタログ解決、preset/bundle選択、プラグイン管理、DSH/Cordis接着、ウィザード | TS |
| メッセージ監視 | `src/dsh-adapter/message-observer.ts` | 要約の単一パス整形（`cleanRenderSummary`、64文字以上） | 封筒生成、検証後の単一`deepFreeze`と購読者間共有、スキーマ検証、購読配信 | 一部 |
| 更新・インストーラー | `src/update.ts`、`src/updateHost.ts`、`src/updateMeta.ts`、`src/windowsInstaller.ts`、`src/updateProcess.ts` | `semver_compare`のみ | ネットワーク、GitHub API、ファイル更新、プロセス起動、インストール、node-semver範囲判定 | TS |
| 設定・入力・クリップボード | `src/settings/*`、`src/utils/{inputPaste.ts,keymap.ts,clipboard.ts,shellQuote.ts,draftWordBoundary.ts,mentions.ts}`、`src/history.ts`、`src/sessionHistory.ts` | なし | 設定、キーマップ、ペースト正規化、OSクリップボード、履歴、パス・シェル処理 | TS |
| 承認・質問・セッション制御 | `src/dsh-adapter/approvals.ts`、`src/dsh-adapter/channel/mode*.ts`、`src/dsh-adapter/channel/mode-event-folds.ts`、`src/channel/questions.ts`、`src/dsh-adapter/channel/core/*`、`src/adapter/*`、`src/agent/*` | なし | 承認キューのlive判定、モード・権限fold（スナップショット配列単位の複合foldキャッシュ）、セッション採用、イベント契約、ポート定義 | TS |
| UI・テーマ・翻訳・タスク表示 | `src/components/*`、`src/screens/*`、`src/theme*.ts`、`src/i18n.ts`、`src/tips.ts`、`src/tuiDisplayPrefs.ts` | 描画プリミティブとYogaのみ | React/Inkコンポーネント、画面、テーマ、翻訳、ティップス、表示設定 | TS |

### TSのまま維持する領域と理由

| 対象 | 現在の実装 | 維持する理由 |
| --- | --- | --- |
| Markdown字句解析・ハイライト・レンダラー・拡張 | `src/terminal-utils/{markdown.ts,cliHighlight.ts,syntaxRuns.ts,math.ts,cjk-emphasis.ts}`、`src/components/StreamingMarkdown.tsx` | `marked`／`highlight.js`の言語定義とテーマ・リンク・数式レンダリングの結合が強く、Rust化してもWASM境界の受け渡しが増える |
| セッションログ・Claude・CodexのJSONL解析 | `src/dsh-adapter/compat/sessionLog.ts`、`src/dsh-adapter/sessions/*`、`src/backends/claude/transcript-file.ts`、`older-history.ts`、`preview.ts`、`src/backends/codex/rollout-preview.ts` | V8の`JSON.parse`と文字列処理が速く、WASMへ丸ごと渡して再シリアライズすると転送コピーと二重解析で逆に遅くなる |
| キー入力の状態管理・非ESC高速経路・`wrapAnsi`ストリーミング | `src/ink/parse-keypress.ts`、`wrapAnsi.ts` | 小さい入力へのWASM呼び出しはオーバーヘッドが支配的で、状態機械と増分折返しはTSのままが速い |
| 状態投影本体 | `src/channel/projection.ts`、`src/channel/activity.ts`、`src/dsh-adapter/trajectory/{projection.ts,agent-source.ts,aggregate.ts,wave.ts}` | JSオブジェクト参照・React状態・増分更新と密結合しており、イベント単位のWASM往復はコピーが増える。trajectoryのfrom-scratch foldはJSON往復のコピーと二重解析が支配的で、TSより約22倍遅かったためRust経路を持たない |
| Claude/Codex/ACPの変換・セッション | `src/backends/claude/translate/*`、`replay.ts`、`codex/translate/*`、`acp/translate.ts`、各`session/*` | ツール表示・i18n・SDKコールバック・プロセス管理と結合し、ライブ処理はイベント単位のWASM化に適さない。replayのバッチ化は別途検討対象 |
| セッションツリーのグラフ処理・一覧・索引 | `src/dsh-adapter/sessionTree.ts`、`sessions/{list.ts,store.ts,recovery.ts}` | イベント本体とオブジェクト参照を多数保持するため、Rust化にはフラットな記述子設計と大規模な差分検証が必要 |
| CLI探索・プラグインカタログ・メッセージ監視の配信・更新I/O | `src/backends/shared/cli-discovery.ts`、`src/dsh-adapter/{plugin.ts,backend-assembly.ts,message-observer.ts}`、`src/update*.ts` | ファイル・プロセス・ネットワーク・Cordis/Node APIが主体で、純粋処理よりI/Oが支配的。メッセージ要約の整形はRustを使い、封筒は検証後に1回freezeして購読者間で共有する |
| TSフォールバック | `stringWidth.ts`、`wrap-text.ts`、`wrapAnsi.ts`、`sliceAnsi.ts`、`Ansi.tsx`、`diff-rust.ts`、`markdown.ts`、`latex.ts`、`bmp.ts`、`rollout-preview.ts`、`sanitize.ts`、`status.js`など | WASM未検出・`DSH_TUI_*_RUST=0`・孤立サロゲート・U+094D・特殊文字種・WASM slower領域を担当する安全経路 |

## 今後の置き換え候補

速度・メモリ効率への寄与が大きい順の候補。実アプリのCPU・ヒープprofileは未取得のため、着手前に計測を挟む。

| 番号 | 対象 | 現在の実装 | 根拠 | 次の一手 |
| --- | --- | --- | --- | --- |
| 1 | Claude replay/translateのバッチ処理 | `src/backends/claude/translate/*`、`replay.ts`はTS | 合成3,000メッセージのreplayで12.0ms。変換・イベント生成・中間配列がCPUとメモリを使う | live変換はTSに残し、replay/load older/previewのみRustで一括変換。ツール表示・i18nはTSへ渡し、イベント単位のWASM境界を避ける |
| 2 | channel projection＋trajectory agent-sourceの再生fold | 状態投影・trajectory fold・agent-sourceはTS | 17,000イベントでprojector 18.6ms、trajectory agent-source 10.0ms。イベント・行・trajectoryデータを多重に保持する | replay専用のRust foldはRawTrajectory全体のJSON往復を避け、型付きバイナリまたは差分記述子で渡す。まず長イベント列で境界コピーを含めて計測し、TSより速くなった場合だけ採用する |
| 3 | 承認・権限・モードのイベント走査 | `approvals.ts`、`channel/mode-permission.ts`、`mode-permission-actions.ts`、`mode-actions.ts`はTS | `snapshotLiveSessionEvents`で操作ごとに全履歴を走査するため、長セッションではO(n) | 追記型イベントインデックスをRustまたはJSキャッシュで持ち、live判定とmode foldを差分更新する。まず長セッションで計測する |
| 4 | 起動時のCLI探索・プラグインカタログ解決 | `cli-discovery.ts`、`backend-assembly.ts`、`plugin.ts`、`plugins-info.ts`はTS | 起動・バックエンド切替・プラグイン一覧生成でファイル探索と純粋な解決処理が走る。CLI探索は1,543行 | CLI探索は必要ならネイティブRustヘルパー、マニフェスト・依存解決はWASM候補。起動時間を先に計測する |
| 5 | メッセージ監視の封筒検証・配信 | `src/dsh-adapter/message-observer.ts`（要約整形はRust済み、封筒は検証後に1回freezeして共有） | 購読プラグインがあるとメッセージごとにスキーマ検証・配信を行う | 購読ありのCPU・メモリを計測し、封筒検証・正規化の純粋部分だけをRust化する |
| 6 | 更新のsemver範囲判定・クリップボード／OSヘルパー | `src/update.ts`、`src/updateHost.ts`、`src/utils/clipboard.ts`はTS | `validRange`／`satisfies`はnode-semverのまま。クリップボードはOSごとの外部ヘルパーを複数起動する | 更新時のみの処理なので優先度は低い。ネイティブRustヘルパーは配布とプラットフォーム検証のコストを含めて判断する |
| 7 | TUI描画層の全面Rust化 | `src/ink`、`src/components`、`src/screens`、`src/native-ts`はTS/TSX | 約120,800行。React/Inkのツリー更新・入力・画面状態が残る | 今回のWASM置き換えとは別規模のプロジェクトとして扱う。速度・メモリ効果は大きいが、描画・入力・状態管理の再設計が必要 |

## `/update`

このフォークの`/update`は、`puyokura/dsh-TUI-rs`のGitHub Releaseで配布される`dsh-tui-<version>.tgz`を更新元にする。GitHub APIの`releases/latest`で最新版とtarballアセットを確認し、プロファイル更新では`dsh plugin --profile <profile> add <tarball URL>`を実行する。リリース取得に失敗した場合はnpm registryへフォールバックするが、インストール元がこのフォークの場合は上流の同名パッケージへ置き換えない。スタンドアロン実行では同じリポジトリのリリースアセットと`SHA256SUMS`を使う。タグをpushすると`.github/workflows/release-tarball.yml`がRust成果物入りtarballをビルドし、`CHANGELOG.md`の該当版だけを本文にしてGitHub Releaseへ添付する。

## 残件

- `dsh-tui-image`の同梱はビルドしたプラットフォーム向けのみ。他のプラットフォームではTSフォールバックになるため、必要なら対応バイナリを追加する
- `dsh-rules@0.1.7`はdsh `0.4.0-rc.1`非対応としてスキップされる警告が残る（既存環境側の互換性問題）
- `src/channel/projection.ts`、`src/channel/activity.ts`の状態を持つ投影本体は、JSオブジェクト参照・React状態と密結合しているためTSのまま。`src/dsh-adapter/trajectory/projection.ts`のfrom-scratch fold・増分更新・aggregate・waveもTS
- ライブRPCのJSON解釈とCLI/updateのI/O・プロセス・ネットワーク処理は、WASM境界のコピーとNode API依存のためTSのまま。Codex app-serverのstdout/stderr行分割もTSで処理する
