/**
 * 精简 Tips 池 —— 启动首屏轮换（LogoV2）与 `/tips` 命令面板共用。
 *
 * 设计约定：
 * - 每条 tip 一句话，中文 ≤ 约 60 字符、英文 ≤ 约 100 字符，首屏单行可读
 *   （窄终端自动截断）；
 * - 文案只讲"用户能立刻用上"的操作，不讲实现细节；
 * - id 稳定（面板按 id 去重/排序），group 用于 `/tips` 面板分组展示；
 * - 与 docs/user-guide.md 同源：文档是详版，这里是精版，覆盖全部功能面。
 */

export type TipGroup = 'keys' | 'commands' | 'workflow' | 'display' | 'pitfalls'

export interface Tip {
  id: string
  group: TipGroup
  zh: string
  en: string
  ja: string
}

export const TIP_GROUP_LABELS: Record<TipGroup, { zh: string; en: string; ja: string }> = {
  keys: { zh: '快捷键', ja: 'ショートカット', en: 'Shortcuts' },
  commands: { zh: '命令', ja: 'コマンド', en: 'Commands' },
  workflow: { zh: '工作流', ja: 'ワークフロー', en: 'Workflow' },
  display: { zh: '界面与个性化', ja: '表示', en: 'Display' },
  pitfalls: { zh: '避坑', ja: '注意点', en: 'Gotchas' },
}

export const TIPS: readonly Tip[] = [
  // ── 快捷键 ────────────────────────────────────────────────
  {
    id: 'keys-rewind',
    group: 'keys',
    zh: '空输入双击 Esc = 时间回溯，可改完重发', ja: '空の入力状態で Esc を 2 回押すと時間を巻き戻せる。編集して再送',
    en: 'Double-Esc on empty input rewinds time; edit and resend',
  },
  {
    id: 'keys-esc-levels',
    group: 'keys',
    zh: 'Esc 逐层收：帮助 → 图片预览 → 命令/文件菜单 → 清选区 → 清附加 → 清空', ja: 'Esc で段階的に閉じる：ヘルプ → プレビュー → メニュー → 選択範囲 → コンテキストチップ → 入力のクリア',
    en: 'Esc peels layers: help → preview → menus → selection → context chip → clear input',
  },
  {
    id: 'keys-ctrl-o',
    group: 'keys',
    zh: 'Ctrl+O 展开/收起思考全文与工具详情', ja: 'Ctrl+O で思考の全文とツール詳細を展開・折りたたみ',
    en: 'Ctrl+O expands thinking text and tool details',
  },
  {
    id: 'keys-ctrl-r',
    group: 'keys',
    zh: 'Ctrl+R 搜索输入历史，重复按跳下一匹配', ja: 'Ctrl+R で入力履歴を検索、もう一度押すと次の一致へ',
    en: 'Ctrl+R searches input history; press again for next match',
  },
  {
    id: 'keys-ctrl-t',
    group: 'keys',
    zh: 'Ctrl+T 打开会话轨迹场景（同 /trace）', ja: 'Ctrl+T でセッションの軌跡画面を開く（/trace と同じ）',
    en: 'Ctrl+T opens the session trajectory scene (same as /trace)',
  },
  {
    id: 'keys-traj-fail',
    group: 'keys',
    zh: '轨迹里 [ / ] 跳上/下一个失败点，{ / } 跳轮次', ja: '軌跡内では [ / ] で失敗箇所、{ / } でターンを移動',
    en: 'In trajectory: [ / ] jump failures, { / } jump turns',
  },
  {
    id: 'keys-traj-query',
    group: 'keys',
    zh: '轨迹按 / 查询：tool:kind:err:>10s tok>1k 等字段', ja: '軌跡では / で検索：tool: や err:、>10s、tok>1k などのフィールド',
    en: 'In trajectory, / queries fields like tool:, err:, >10s, tok>1k',
  },
  {
    id: 'keys-ctrl-g',
    group: 'keys',
    zh: 'Ctrl+G 用 $VISUAL/$EDITOR 编辑器编辑当前输入', ja: 'Ctrl+G で $VISUAL/$EDITOR のエディタで現在の入力を編集',
    en: 'Ctrl+G edits your input in the $VISUAL/$EDITOR editor',
  },
  {
    id: 'keys-vim',
    group: 'keys',
    zh: '/vim 开启输入框 vim 编辑：Esc 切 normal，i/a/o 回 insert', ja: '/vim で入力欄の vim 編集を有効にする：Esc で normal、i/a/o で insert に戻る',
    en: '/vim enables vim editing: Esc to normal, i/a/o back to insert',
  },
  {
    id: 'keys-ctrl-enter',
    group: 'keys',
    zh: 'Ctrl+Enter 打断当前回合并立即发送', ja: 'Ctrl+Enter で現在のターンを中断して即送信',
    en: 'Ctrl+Enter interrupts the turn and sends immediately',
  },
  {
    id: 'keys-shift-enter',
    group: 'keys',
    zh: 'Shift+Enter 换行；终端不认修饰键时用 Ctrl+J', ja: 'Shift+Enter で改行。修飾キーが効かない端末では Ctrl+J',
    en: 'Shift+Enter inserts a newline; Ctrl+J works when modifiers are lost',
  },
  {
    id: 'keys-ctrl-e',
    group: 'keys',
    zh: 'Ctrl+E：输入框到行尾；转录中展开隐藏旧消息', ja: 'Ctrl+E：入力欄では行末へ、トランスクリプトでは古いメッセージを表示',
    en: 'Ctrl+E: line end in input; reveals old messages in transcript',
  },
  {
    id: 'keys-ctrl-l',
    group: 'keys',
    zh: 'Ctrl+L 清屏并强制重绘，画面花了按它', ja: 'Ctrl+L で画面をクリアして強制再描画。表示が崩れたらこれ',
    en: 'Ctrl+L clears and force-redraws a garbled screen',
  },
  {
    id: 'keys-ctrl-p',
    group: 'keys',
    zh: 'Ctrl+P 切换启动时的上下文加载面板', ja: 'Ctrl+P で起動時に読み込まれたコンテキストパネルを切り替え',
    en: 'Ctrl+P toggles the startup loaded-context panel',
  },
  {
    id: 'keys-home-end',
    group: 'keys',
    zh: 'Home/End 到行首/行尾，Ctrl+E 到行尾', ja: 'Home/End で行頭/行末へ、Ctrl+E でも行末へ',
    en: 'Home/End jump to line start/end; Ctrl+E to line end',
  },
  {
    id: 'keys-ctrl-a',
    group: 'keys',
    zh: 'Ctrl+A 子代理面板：Enter 看详情 · X 中断 · Esc 关', ja: 'Ctrl+A でサブエージェントパネル。Enter で詳細 · X で中断 · Esc で閉じる',
    en: 'Ctrl+A opens the subagent dashboard; Enter details, X interrupt, Esc close',
  },
  {
    id: 'keys-edit-keys',
    group: 'keys',
    zh: 'Ctrl+U/K/W 快速删行首/行尾/前一词', ja: 'Ctrl+U/K/W で行頭/行末/直前の単語まで削除',
    en: 'Ctrl+U/K/W delete to line start, end, or previous word',
  },
  {
    id: 'keys-shift-tab',
    group: 'keys',
    zh: 'Shift+Tab 循环会话模式：默认→计划→完全访问（挂了第三方权限预设时按 registry 顺序追加到末尾）', ja: 'Shift+Tab でセッションモードを循環：デフォルト → プラン → 完全アクセス（サードパーティの権限プリセットは registry 順で末尾に追加）',
    en: 'Shift+Tab cycles modes: default → plan → full access (third-party presets append in registry order)',
  },
  {
    id: 'keys-shift-up',
    group: 'keys',
    zh: 'Shift+↑ 进入消息选择模式，Enter 展开单条', ja: 'Shift+↑ でメッセージ選択モードに入り、Enter で 1 件展開',
    en: 'Shift+↑ enters message selection; Enter expands one row',
  },
  {
    id: 'keys-help',
    group: 'keys',
    zh: '按 ? 随时查看快捷键菜单（输入框为空时）', ja: '入力欄が空のとき ? でいつでもショートカットメニューを表示',
    en: 'Press ? anytime for the shortcut menu (empty input)',
  },
  {
    id: 'keys-paste',
    group: 'keys',
    zh: 'Ctrl+V 或 Alt+V 粘贴文本、文件路径或图片附件；/settings 可改快捷键', ja: 'Ctrl+V または Alt+V でテキスト・ファイルパス・画像添付を貼り付け。/settings でキー割り当てを変更可能',
    en: 'Ctrl+V or Alt+V pastes text, file paths, or image attachments; remappable in /settings',
  },
  {
    id: 'keys-slash-search',
    group: 'keys',
    zh: '转录态按 / 全文搜索，n / N 前后跳转', ja: 'トランスクリプト画面では / で全文検索、n / N で前後の一致へ',
    en: 'In transcript mode, / searches; n / N jump between hits',
  },
  {
    id: 'keys-mouse-click',
    group: 'keys',
    zh: '工具卡/thinking/摘要点击展开，子代理卡点击看详情；输入框点击定位光标', ja: 'ツールカード・thinking・要約の行をクリックで展開、サブエージェントカードはクリックで詳細。入力欄クリックでカーソル移動',
    en: 'Click tool/thinking/summary rows to fold; subagent cards open detail; click input to move caret',
  },
  {
    id: 'keys-mouse-scenes',
    group: 'keys',
    zh: '轨迹与 /settings 支持鼠标：行点击跳转/编辑，滚轮移动光标或焦点', ja: '軌跡と /settings はマウス対応：行クリックで移動/編集、ホイールでカーソルやフォーカスを移動',
    en: 'Trajectory and /settings take the mouse: row clicks jump/edit, the wheel moves cursor or focus',
  },
  {
    id: 'keys-session-screen',
    group: 'keys',
    zh: '会话管理界面：←/→ 切栏，会话栏 Enter 进会话、工作区栏 Enter 开菜单（初始焦点在工作区栏）', ja: 'セッション管理画面：←/→ でペイン切替。セッション一覧は Enter でセッションへ入り、ワークスペース欄は Enter でメニューを開く（初期フォーカスはワークスペース欄）',
    en: 'Session manager: ←/→ switch panes; Enter enters a session (list) or opens the workspace menu (rail)',
  },
  {
    id: 'keys-session-actions',
    group: 'keys',
    zh: '会话管理界面：Ctrl+N 新建、Ctrl+X 停止后台会话、Ctrl+L 重读列表、打字即筛选', ja: 'セッション管理画面：Ctrl+N 新規作成 · Ctrl+X バックグラウンドセッションを停止 · Ctrl+L 再読み込み · 入力で絞り込み',
    en: 'Session manager: Ctrl+N new · Ctrl+X stop a background session · Ctrl+L reload · type to filter',
  },
  {
    id: 'keys-prompt-background',
    group: 'keys',
    zh: '输入框空着按 ←：当前会话转后台并打开会话管理界面（同 /bg）', ja: '入力欄が空のとき ← を押すとこのセッションをバックグラウンドに移し、セッション管理画面を開く（/bg と同じ）',
    en: '← on an empty prompt backgrounds this session and opens the session manager (same as /bg)',
  },
  {
    id: 'keys-jobs-esc',
    group: 'keys',
    zh: '/jobs 面板里 Esc 只关面板，不会中断正在跑的回合', ja: '/jobs パネルでは Esc はパネルを閉じるだけ。実行中のターンは中断しない',
    en: 'In the /jobs panel, Esc only closes the panel — it does not interrupt the turn',
  },
  {
    id: 'keys-settings-arrows',
    group: 'keys',
    zh: '/settings 里 ←/→ 在有选项的字段上循环切换；布尔项仍只认 Enter', ja: '/settings では ←/→ で選択肢のあるフィールドを循環切替。真偽値は Enter のみ',
    en: 'In /settings, ←/→ cycle options on fields that have them; booleans still only toggle with Enter',
  },
  {
    id: 'keys-transcript-page',
    group: 'keys',
    zh: '全屏下 PgUp/PgDn 按页翻消息列表，跟翻书一样', ja: '全画面では PgUp/PgDn でメッセージ一覧をページ送り',
    en: 'Fullscreen: PgUp/PgDn page through the message list like a book',
  },
  {
    id: 'keys-expand-editor',
    group: 'keys',
    zh: 'Ctrl+Shift+E 或输入行尾 ⛶ 展开全屏草稿编辑器，写长文更舒服', ja: 'Ctrl+Shift+E または入力欄末尾の ⛶ で全画面の下書きエディタを開く。長文を書くのに便利',
    en: 'Ctrl+Shift+E or the ⛶ button opens the fullscreen draft editor — great for long posts',
  },
  {
    id: 'keys-composer-fold',
    group: 'keys',
    zh: '粘贴大段（≥6 行或 ≥600 字）折成 ▸ 小条，点它或 Esc 展开；Enter 提交的还是全文', ja: '大きな貼り付け（6行以上または600文字以上）は ▸ の小さな断片に折りたたまれる。クリックか Esc で展開、Enter で全文送信',
    en: 'Big pastes (≥6 lines or ≥600 chars) fold into a ▸ chip; click or Esc expands, Enter sends it all',
  },
  {
    id: 'keys-image-preview',
    group: 'keys',
    zh: '大图预览：←/→ 换张，按 o 用系统看图器打开，缩放走底部按钮（适应/100%/200%/400%/800%），拖动或滚轮平移', ja: '画像プレビュー：←/→ で切替、o でシステムのビューアで開く、ズームは下部ボタン（フィット/100%/200%/400%/800%）、ドラッグかホイールで移動',
    en: 'Image preview: ←/→ switch, o opens in system viewer, zoom via bottom buttons (fit/100/200/400/800%), drag or wheel to pan',
  },

  // ── 命令 ──────────────────────────────────────────────────
  {
    id: 'cmd-new-resume',
    group: 'commands',
    zh: '/new 开新会话；/resume 打开会话管理界面找回历史会话', ja: '/new で新しいセッションを開始。/resume でセッション管理画面を開き、過去のセッションを呼び戻す',
    en: '/new starts a session; /resume opens the session manager to bring back old ones',
  },
  {
    id: 'cmd-session-manager',
    group: 'commands',
    zh: '/resume、/home、/agentview、/bg 和输入框行首 ⌸，进的都是同一个会话管理界面', ja: '/resume・/home・/agentview・/bg・入力欄先頭の ⌸ は、どれも同じセッション管理画面を開く',
    en: '/resume, /home, /agentview, /bg and the ⌸ button all open one session manager',
  },
  {
    id: 'cmd-rename',
    group: 'commands',
    zh: '/rename <标题> 给会话起个好名字', ja: '/rename <タイトル> でセッションに名前を付ける',
    en: '/rename <title> gives the session a proper name',
  },
  {
    id: 'cmd-clear',
    group: 'commands',
    zh: '/clear 只清视图不动会话日志，放心用', ja: '/clear は表示だけを消し、セッションログは消さない。安心して使える',
    en: '/clear wipes the view, not the log',
  },
  {
    id: 'cmd-compact',
    group: 'commands',
    zh: '/compact 压缩上下文，长会话救星', ja: '/compact でコンテキストを圧縮。長いセッションの救世主',
    en: '/compact condenses context — a lifesaver for long sessions',
  },
  {
    id: 'cmd-export',
    group: 'commands',
    zh: '/export 把完整会话导出为 Markdown（含思考）', ja: '/export でセッション全体を Markdown に書き出す（思考も含む）',
    en: '/export saves the full session as Markdown (thinking included)',
  },
  {
    id: 'cmd-btw',
    group: 'commands',
    zh: '/btw 侧问：不打断主回合、不留历史', ja: '/btw は余談の質問：ターンを中断せず、履歴にも残らない',
    en: '/btw asks aside: no interruption, no history',
  },
  {
    id: 'cmd-recap',
    group: 'commands',
    zh: '/recap 总结近期活动并建议标题，a 键应用', ja: '/recap は最近の活動を要約してタイトルを提案、a キーで適用',
    en: '/recap summarizes recent activity and suggests a title; a applies it',
  },
  {
    id: 'cmd-jobs',
    group: 'commands',
    zh: '/jobs 面板实时跟踪后台任务：状态、运行时长、退出码，k 键停止', ja: '/jobs パネルでバックグラウンドジョブをリアルタイムで追跡：状態・実行時間・終了コード。k キーで停止',
    en: '/jobs tracks background jobs live: status, elapsed time, exit code; k kills',
  },
  {
    id: 'cmd-status',
    group: 'commands',
    zh: '/status 看模型、分支、token 与上下文占用', ja: '/status でモデル・ブランチ・token・コンテキスト使用量を表示',
    en: '/status shows model, branch, tokens, and context usage',
  },
  {
    id: 'cmd-cost',
    group: 'commands',
    zh: '/cost 看 token 用量与缓存命中率', ja: '/cost で token 使用量とキャッシュヒット率を表示',
    en: '/cost shows token usage and cache hit rate',
  },
  {
    id: 'cmd-balance',
    group: 'commands',
    zh: '/balance 查 DeepSeek 官方余额，点击行可刷新', ja: '/balance で DeepSeek 公式の残高を確認。行をクリックして更新',
    en: '/balance shows your DeepSeek balance; click the row to refresh',
  },
  {
    id: 'cmd-context',
    group: 'commands',
    zh: '/context 查看已加载的上下文明细', ja: '/context で読み込み済みコンテキストの内訳を表示',
    en: '/context lists the loaded context in detail',
  },
  {
    id: 'cmd-doctor',
    group: 'commands',
    zh: '/doctor 环境自检，出问题先跑它', ja: '/doctor は環境のセルフチェック。不具合が出たらまず実行',
    en: '/doctor checks your environment — run it first when stuck',
  },
  {
    id: 'cmd-config',
    group: 'commands',
    zh: '/config 看配置来源与启动方式', ja: '/config で設定の読み込み元と起動方法を表示',
    en: '/config shows config sources and how you launched',
  },
  {
    id: 'cmd-reload',
    group: 'commands',
    zh: '/reload 重读偏好文件并即时应用（主题/语言/预设/模型/动画）', ja: '/reload は設定ファイルを再読み込みして即時反映（テーマ/言語/プリセット/モデル/アニメーション）',
    en: '/reload re-reads pref files (theme/lang/preset/model/activity) and applies live',
  },
  {
    id: 'cmd-model',
    group: 'commands',
    zh: '/model 同会话换模型，历史不丢', ja: '/model は同じセッションのままモデルを変更。履歴は保持される',
    en: '/model switches in place: session and history are preserved',
  },
  {
    id: 'cmd-effort',
    group: 'commands',
    zh: '/effort 滑杆 ←/→ 实时调推理强度', ja: '/effort はスライダーを ←/→ で操作して推論強度をリアルタイム調整',
    en: '/effort slider tunes reasoning effort live with ←/→',
  },
  {
    id: 'cmd-thinking',
    group: 'commands',
    zh: '/thinking 切换思考块的展开显示', ja: '/thinking で思考ブロックの展開表示を切り替え',
    en: '/thinking toggles expanded thinking display',
  },
  {
    id: 'cmd-color',
    group: 'commands',
    zh: '/color 会话强调色：无参调色板 / <名> 直设 / reset 清除，resume 后仍在', ja: '/color はセッションのアクセント色：引数なしでパレット、<名前> で直接指定、reset で解除。resume 後も維持',
    en: '/color sets a per-session accent: bare = palette, <name> direct, reset clears; survives resume',
  },
  {
    id: 'cmd-tokens',
    group: 'commands',
    zh: '/tokens 看 token 明细与上下文百分比', ja: '/tokens で token の内訳とコンテキスト占有率を表示',
    en: '/tokens shows token details and context percentage',
  },
  {
    id: 'cmd-preset',
    group: 'commands',
    zh: '/preset 切换内核 Agent 预设（standard/chat/ptc 等）', ja: '/preset でカーネルのエージェントプリセットを切り替え（standard/chat/ptc/minimal/cordis）',
    en: '/preset switches the kernel agent preset: standard/chat/ptc/minimal/cordis',
  },
  {
    id: 'cmd-settings',
    group: 'commands',
    zh: '/settings 自定义底栏：开关 TPS/轨迹条/上下文条等', ja: '/settings でステータスバーをカスタマイズ：TPS・軌跡バー・コンテキストバーなど',
    en: '/settings customizes the status bar: TPS, trajectory, context bars',
  },
  {
    id: 'cmd-workspace',
    group: 'commands',
    zh: '/workspace open <路径> 切换工作区', ja: '/workspace open <パス> でワークスペースを切り替え',
    en: '/workspace open <path> switches the workspace',
  },
  {
    id: 'cmd-skills',
    group: 'commands',
    zh: '/skills 浏览技能目录', ja: '/skills でスキルカタログを表示',
    en: '/skills lists the skill catalog',
  },
  {
    id: 'cmd-agents',
    group: 'commands',
    zh: '/agents 列出子代理，Enter 看详情 / X 中断', ja: '/agents でサブエージェント一覧。Enter で詳細、X で中断',
    en: '/agents lists subagents; Enter for details, X to interrupt',
  },
  {
    id: 'cmd-init',
    group: 'commands',
    zh: '/init 一键创建 AGENTS.md 项目规则', ja: '/init で AGENTS.md のプロジェクトルールを一括作成',
    en: '/init creates AGENTS.md project rules',
  },
  {
    id: 'cmd-provider',
    group: 'commands',
    zh: '/provider 交互式管理模型提供方：添加、编辑、删除', ja: '/provider でモデルプロバイダーを対話的に追加・編集・削除',
    en: '/provider adds, edits or deletes model providers interactively',
  },
  {
    id: 'cmd-login',
    group: 'commands',
    zh: '/login 查看凭证状态；/logout 登出', ja: '/login で認証情報の状態を確認、/logout でログアウト',
    en: '/login shows credential status; /logout signs out',
  },
  {
    id: 'cmd-mcp',
    group: 'commands',
    zh: '/mcp 查看 MCP 服务器与工具连接', ja: '/mcp で MCP サーバーとツールの接続状況を確認',
    en: '/mcp lists MCP servers and their tools',
  },
  {
    id: 'cmd-plugins',
    group: 'commands',
    zh: '/plugin 装 / 卸 / 启停插件；check <清单路径> 诊断兼容性', ja: '/plugin でプラグインのインストール/削除/有効化・無効化。check <マニフェスト> で互換性を診断',
    en: '/plugin installs, removes and switches plugins; check <manifest> diagnoses one',
  },
  {
    id: 'cmd-update',
    group: 'commands',
    zh: '/update 自动更新 TUI 并重启恢复会话', ja: '/update で TUI を自動更新し、再起動してセッションを復元',
    en: '/update updates the TUI and restarts, resuming the session',
  },
  {
    id: 'cmd-restart',
    group: 'commands',
    zh: '/restart 重启进程并恢复本会话', ja: '/restart でプロセスを再起動し、このセッションを復元',
    en: '/restart relaunches the process and resumes this session',
  },
  {
    id: 'cmd-permission',
    group: 'commands',
    zh: '/permission 弹出由 DSH registry 提供的权限预设选择器', ja: '/permission で DSH registry が提供する権限プリセットの選択画面を開く',
    en: '/permission opens the DSH registry-backed permission-preset picker',
  },
  {
    id: 'cmd-plan-goal',
    group: 'commands',
    zh: '/plan 计划模式；/goal 设置会话目标', ja: '/plan で計画モードに。/goal でセッションのゴールを設定',
    en: '/plan enters plan mode; /goal sets a session goal',
  },

  // ── 工作流 ────────────────────────────────────────────────
  {
    id: 'flow-steer',
    group: 'workflow',
    zh: '模型工作时：Enter 加塞、Tab 排队、Ctrl+Enter 打断；/ 命令照常执行', ja: '実行中は Enter で追加指示、Tab で順番待ち、Ctrl+Enter で中断。/ コマンドは通常通り実行できる',
    en: 'While working: Enter steers, Tab queues, Ctrl+Enter interrupts; / commands still run',
  },
  {
    id: 'flow-alt-up',
    group: 'workflow',
    zh: 'Alt+Up 取回最后一条消息，改完重发', ja: 'Alt+Up で最後のメッセージを呼び戻し、編集して再送',
    en: 'Alt+Up retrieves the last message to edit and resend',
  },
  {
    id: 'flow-rewind-fork',
    group: 'workflow',
    zh: '时间回溯会 fork 新会话，原消息回到输入框', ja: '巻き戻すと新しいセッションにフォークされ、元のメッセージが入力欄に戻る',
    en: 'Rewind forks a session; your message returns to the input',
  },
  {
    id: 'flow-tree',
    group: 'workflow',
    zh: '/tree 打开会话分叉树：悬停预览、点击回退/分叉/切分支', ja: '/tree でセッションの分岐ツリーを開く：ホバーでプレビュー、クリックで巻き戻し/フォーク/ブランチの切り替え',
    en: '/tree opens the session tree: hover to preview, click to rewind/fork/adopt',
  },
  {
    id: 'flow-tree-search',
    group: 'workflow',
    zh: '/tree 顶部搜索框直接打字过滤分支', ja: '/tree 上部の検索ボックスに入力するとブランチを絞り込める',
    en: 'In /tree, type in the search box to filter branches',
  },
  {
    id: 'flow-fork-copy',
    group: 'workflow',
    zh: '/fork 把当前会话复制成可恢复副本，原会话不受影响', ja: '/fork で現在のセッションを復元可能な複製に。元のセッションは影響を受けない',
    en: '/fork copies the session into a resumable twin; the original is untouched',
  },
  {
    id: 'flow-session-park',
    group: 'workflow',
    zh: '切换会话只是停放（先放一边），回合照跑不打断；被其他 TUI 终端占用的会标红、进不去', ja: 'セッションの切り替えは一時停止するだけ（ターンは動き続ける）。他の TUI が使用中のセッションは赤くなり入れない',
    en: 'Switching a session just parks it (the turn keeps running); a session held elsewhere turns red',
  },
  {
    id: 'flow-draft-kept',
    group: 'workflow',
    zh: '去 /settings、会话管理界面、轨迹转一圈再回来，草稿（含暂存图片）原样还在', ja: '/settings・セッション管理画面・軌跡を行き来しても、下書き（一時保存した画像も）はそのまま残る',
    en: 'Leave for /settings, the session manager or trajectory: your draft (images too) is still there',
  },
  {
    id: 'flow-first-launch',
    group: 'workflow',
    zh: '首次普通启动（不带 --resume、工作区目标或首条提示词）落在会话管理界面选工作区，之后直接进对话', ja: '初回の通常起動（--resume・ワークスペース指定・最初のプロンプトなし）ではセッション管理画面でワークスペースを選び、以降は直接チャットへ',
    en: 'First plain launch (no --resume/workspace/prompt) opens the session manager; then straight to chat',
  },
  {
    id: 'flow-prompt-background-return',
    group: 'workflow',
    zh: '/bg 或空输入 ← 之后，再按 Esc 回到刚转后台的那个会话', ja: '/bg（または空入力で ←）の後、Esc で先ほどバックグラウンドに移したセッションに戻る',
    en: 'After /bg (or ← on empty input), Esc takes you back to the session you just backgrounded',
  },
  {
    id: 'flow-dialog-paste',
    group: 'workflow',
    zh: '问卷、计划评审和插件对话框里都能 Ctrl+V 粘贴文本', ja: '質問・計画レビュー・プラグインのダイアログでも Ctrl+V でテキストを貼り付けできる',
    en: 'Question, plan-review and plugin dialogs all accept Ctrl+V paste',
  },
  {
    id: 'flow-ide-selection',
    group: 'workflow',
    zh: 'VS Code 扩展 ≥0.7.0：选中代码后输入框下方显示 ⧉ N lines selected，发送自动附上选中行', ja: 'VS Code 拡張 ≥0.7.0：コードを選択すると入力欄の下に ⧉ N lines selected と表示され、送信時に選択行が自動で付く',
    en: 'VS Code extension ≥0.7.0: select code to show ⧉ N lines selected below input; sent with the message',
  },
  {
    id: 'flow-image-adapt',
    group: 'workflow',
    zh: '粘贴超尺寸图先等比缩放或转格式；需重编码的动图直接拒绝，不悄悄丢帧', ja: 'サイズ超過の画像はまず縮小または形式変換。再エンコードが必要なアニメーション画像は拒否し、フレームを黙って捨てることはしない',
    en: 'Oversized images get scaled or converted first; animated ones needing re-encode are refused',
  },
  {
    id: 'flow-search',
    group: 'workflow',
    zh: 'Ctrl+R 搜历史输入；转录态 / 搜会话全文', ja: 'Ctrl+R で入力履歴を検索、トランスクリプトでは / で会話全文を検索',
    en: 'Ctrl+R searches input history; / searches the transcript',
  },
  {
    id: 'flow-at',
    group: 'workflow',
    zh: '@ 补全支持模糊匹配；@src/ 直达该目录', ja: '@ はファジーマッチでファイルを補完。@src/ でそのディレクトリを直接指定',
    en: '@ completes files with fuzzy matching; @dir/ lists that directory',
  },
  {
    id: 'flow-mention-lines',
    group: 'workflow',
    zh: '@src/a.ts#L12-14 精确引用文件行区间', ja: '@src/a.ts#L12-14 のように行範囲を指定して正確に引用',
    en: 'Append #L12-14 to an @ path to cite exact line ranges',
  },
  {
    id: 'flow-question-type',
    group: 'workflow',
    zh: '问卷选项行直接打字 = 选项 + 自定义文本一起提交', ja: '質問の選択肢行に直接入力すると、選択肢とカスタムテキストをまとめて送信',
    en: 'Typing on a question row submits option + custom text',
  },
  {
    id: 'flow-question-arrows',
    group: 'workflow',
    zh: '多题问卷用 ←/→ 换题，不提交；输入行要先把光标移到行首或行尾', ja: '複数質問では ←/→ で質問を切り替え、送信はしない。入力行ではカーソルを行頭か行末に置く',
    en: 'In a multi-question ask, ←/→ switches questions; on the input row the caret must be at the edge',
  },
  {
    id: 'flow-question-fold',
    group: 'workflow',
    zh: '问卷面板 Ctrl+K 或点标题行折叠；挂起时 Esc/Ctrl+C 先展开，不直接取消', ja: '質問パネルは Ctrl+K またはタイトル行のクリックで折りたたむ。保留中に Esc/Ctrl+C を押すとまず展開され、すぐに取り消されることはない',
    en: 'Fold the question panel with Ctrl+K or its header; when pending, Esc/Ctrl+C expands first',
  },
  {
    id: 'flow-plan-review',
    group: 'workflow',
    zh: '计划评审按 1 / 2 数字键快速批准或反馈', ja: '計画レビューは 1 / 2 の数字キーで承認またはフィードバックをすばやく行う',
    en: 'Plan review: press 1 / 2 to approve or give feedback fast',
  },
  {
    id: 'flow-approval',
    group: 'workflow',
    zh: '审批条按 1 允许（仅本次）/ 2 拒绝', ja: '承認バーは 1 で許可（今回のみ）、2 で拒否',
    en: 'Approval bar: 1 allows once, 2 rejects',
  },
  {
    id: 'flow-goals',
    group: 'workflow',
    zh: '模型写 Goals/Todos 时面板自动出现，无需操作', ja: 'モデルが Goals/Todos を書くとパネルが自動で表示される。操作は不要',
    en: 'Goals/Todos appear automatically when the model writes them',
  },
  {
    id: 'flow-recap-open',
    group: 'workflow',
    zh: '打开会话自动出回顾摘要，点击回顾行展开详情', ja: 'セッションを開くと振り返りの要約が自動表示される。行をクリックすると詳細が展開される',
    en: 'Opening a session auto-shows a recap; click the row to expand',
  },
  {
    id: 'flow-file-actions',
    group: 'workflow',
    zh: '全屏模式下点击转录中的文件路径：打开/定位/复制', ja: '全画面モードでトランスクリプトのファイルパスをクリック：開く/場所を表示/コピー',
    en: 'Click a file path in the transcript (fullscreen): open, reveal, copy',
  },
  {
    id: 'flow-btw-copy',
    group: 'workflow',
    zh: '/btw 面板按 c 一键复制答案', ja: '/btw パネルでは c キーで回答をコピー',
    en: 'In /btw, press c to copy the answer',
  },

  // ── 界面与个性化 ──────────────────────────────────────────
  {
    id: 'disp-statusbar',
    group: 'display',
    zh: '底栏 TPS、轨迹条默认关，上下文条默认开；都在 /settings 逐项开关', ja: 'TPS と軌跡バーは既定でオフ、コンテキストバーはオン。すべて /settings で個別に切り替え',
    en: 'TPS and trajectory bars are off by default, context bar on; all switch in /settings',
  },
  {
    id: 'disp-statusbar-session-id',
    group: 'display',
    zh: '底栏可显示短会话 ID（# 前 8 位），与日志文件名对应，/settings 里开', ja: 'ステータスバーに短いセッション ID（# の後 8 文字、ログファイル名と対応）を表示できる。/settings で有効化',
    en: 'Footer can show the short session id (# + 8 chars, matches the log filename) — enable in /settings',
  },
  {
    id: 'disp-statusbar-title',
    group: 'display',
    zh: '底栏可显示会话标题；/rename 随时改', ja: 'ステータスバーにセッションのタイトルを表示できる。/rename でいつでも変更',
    en: 'Footer can show the session title; rename anytime with /rename',
  },
  {
    id: 'disp-statusbar-fields',
    group: 'display',
    zh: '底栏字段逐项开关：token 总量、git 分支、模式、活动摘要…… /settings 里配', ja: 'ステータスバーの項目は個別にオン/オフ可能：token 合計、git ブランチ、モード、活動サマリーなど。/settings で設定',
    en: 'Footer fields are per-field switches: token totals, git branch, mode, activity — set in /settings',
  },
  {
    id: 'disp-statusbar-compact',
    group: 'display',
    zh: '底栏 compact 开=单行收纳；关=左右分组（指标在左、位置在右）', ja: 'ステータスバーの compact オン＝ 1 行にまとめる、オフ＝指標を左・位置を右に分ける',
    en: 'Footer compact on = one merged line; off = metrics left, location right',
  },
  {
    id: 'disp-statusbar-hint',
    group: 'display',
    zh: "空闲时 '? 查看快捷键' 常驻提示也是底栏开关（shortcutHint）", ja: '待機中の「? でショートカット」常時ヒントもステータスバーのスイッチ（shortcutHint）',
    en: 'The idle "? for shortcuts" reminder is itself a footer switch (shortcutHint)',
  },
  {
    id: 'disp-cost',
    group: 'display',
    zh: '底栏花费估算 ≈¥ 峰/谷：仅官方 DeepSeek 显示，/settings 可关', ja: 'ステータスバーのコスト概算 ≈¥（ピーク/オフピーク）は公式 DeepSeek のみ表示。/settings でオフにできる',
    en: 'Footer cost estimate (peak/idle) shows only for official DeepSeek; toggle in /settings',
  },
  {
    id: 'disp-context-warn',
    group: 'display',
    zh: '上下文 ≥80% 变琥珀预警，该 /compact 了', ja: 'コンテキストが 80% 以上で琥珀色の警告。そろそろ /compact',
    en: 'Context ≥80% turns amber — time to /compact',
  },
  {
    id: 'disp-tps-color',
    group: 'display',
    zh: 'TPS 仪表：≥50 绿 / ≥20 黄 / <20 红', ja: 'TPS ゲージ：≥50 で緑 / ≥20 で黄 / <20 で赤',
    en: 'TPS gauge: ≥50 green / ≥20 yellow / <20 red',
  },
  {
    id: 'disp-theme',
    group: 'display',
    zh: '/theme auto 跟随终端背景色；/theme <名> 直接切', ja: '/theme auto はターミナルの背景色に追従、/theme <名前> で直接切り替え',
    en: '/theme auto follows your terminal; /theme <name> switches directly',
  },
  {
    id: 'disp-theme-custom',
    group: 'display',
    zh: '主题：~/.dsh-tui/themes/<名>.json 或 npm 插件注册，即时热切换', ja: 'テーマ：~/.dsh-tui/themes/<名前>.json か npm プラグインの登録。即時にホットスワップ可能',
    en: 'Themes: ~/.dsh-tui/themes/<name>.json or npm plugin registration, hot-swappable',
  },
  {
    id: 'disp-theme-status',
    group: 'display',
    zh: '/theme status 查看 auto 实际解析到的色板', ja: '/theme status で auto が実際に解決したカラーパレットを表示',
    en: '/theme status shows which palette auto resolved to',
  },
  {
    id: 'disp-lang',
    group: 'display',
    zh: '/lang zh|en 界面语言即时切换', ja: '/lang zh|en で UI の表示言語を即座に切り替え',
    en: '/lang zh|en switches UI language instantly',
  },
  {
    id: 'disp-activity',
    group: 'display',
    zh: '/activity frames comet 换状态行动画（35 种）', ja: '/activity frames comet でスピナーを変更（35 種類）',
    en: '/activity frames comet changes the spinner (35 presets)',
  },
  {
    id: 'disp-diff-layout',
    group: 'display',
    zh: '/settings 里 diffLayout 切双栏/单栏 diff', ja: '/settings の diffLayout で diff を左右分割/統合表示に切り替え',
    en: 'In /settings, diffLayout switches split/unified diff',
  },
  {
    id: 'disp-minimal-ui',
    group: 'display',
    zh: '/settings「极简界面」只精简装饰；内核「极简模式」预设减少模型可用工具', ja: '/settings の「ミニマル表示」は装飾を減らすだけ。カーネルの「ミニマルモード」プリセットはモデルが使えるツールを減らす',
    en: 'Minimal UI (/settings) trims decorations only; the kernel Minimal preset cuts the model\'s tools',
  },
  {
    id: 'disp-settings-save',
    group: 'display',
    zh: '/settings 改动自动保存，Esc 直接退出', ja: '/settings の変更は自動保存。Esc ですぐ終了',
    en: '/settings saves every change; Esc exits straight away',
  },
  {
    id: 'disp-thinking-fold',
    group: 'display',
    zh: '/settings 里 thinkingFold：preview 折叠 / full 全展开', ja: '/settings の thinkingFold：preview は折りたたみ、full は全展開',
    en: 'In /settings, thinkingFold: preview folds, full expands',
  },
  {
    id: 'disp-tool-bg',
    group: 'display',
    zh: '/settings 里 toolBackground 调工具卡背景强调', ja: '/settings の toolBackground でツールカードの背景の強調を調整',
    en: 'In /settings, toolBackground tunes tool-card emphasis',
  },
  {
    id: 'disp-mouse',
    group: 'display',
    zh: '全屏模式鼠标拖选即复制；Esc 取消选区', ja: '全画面ではドラッグ選択ですぐにコピー、Esc で選択解除',
    en: 'Drag-select copies instantly in fullscreen; Esc cancels',
  },
  {
    id: 'disp-keymap',
    group: 'display',
    zh: '/settings → shortcuts 自定义快捷键，改完立即生效', ja: '/settings → shortcuts でショートカットをカスタマイズ。変更は即時反映',
    en: 'Remap shortcuts in /settings → shortcuts; changes apply instantly',
  },
  {
    id: 'disp-hover-footer',
    group: 'display',
    zh: '悬停底栏字段：ctx 原地变等宽压力条，明细走常驻底行，布局不动', ja: 'ステータスバーの項目にホバーすると、ctx がその場で同じ幅のバーに変化。詳細は常設の行に出て、レイアウトは動かない',
    en: 'Hover footer fields: ctx morphs in place into a same-width bar, details on a stable line',
  },
  {
    id: 'disp-wheel-sel',
    group: 'display',
    zh: '滚轮滚动指针下的内容，选区随已选内容协调移动', ja: 'ホイールはポインタ下のコンテンツをスクロール。選択範囲は選択済みの内容に追従して動く',
    en: 'The wheel scrolls content under the pointer; the selection follows its selected content',
  },
  {
    id: 'disp-whale',
    group: 'display',
    zh: '首屏鲸鱼动画（终端 ≥64 列才显示）', ja: '初回のクジラのアニメーションは 64 列以上の端末でのみ表示',
    en: 'The whale intro shows on terminals ≥64 columns',
  },
  {
    id: 'disp-context-legend',
    group: 'display',
    zh: '悬停上下文条看分段图例；读数 ≥80% 琥珀、≥95% 红，该 /compact 了', ja: 'コンテキストバーにホバーすると区間の凡例を表示。80% 以上で琥珀、95% 以上で赤。そろそろ /compact',
    en: 'Hover the context bar for its legend; ≥80% amber, ≥95% red — time to /compact',
  },
  {
    id: 'disp-long-line',
    group: 'display',
    zh: '超过 1000 字符的单行只显示前 1000 字符，行尾标记写明折叠了多少；点它或 Ctrl+O 看全文', ja: '1000 文字を超える 1 行は先頭 1000 文字だけ表示し、行末に折りたたんだ量を示す。クリックか Ctrl+O で全文',
    en: 'Lines over 1000 chars show the first 1000 plus a folded-count marker; click or Ctrl+O for the rest',
  },
  {
    id: 'disp-gutter',
    group: 'display',
    zh: '转录边栏三选一：轮次时间线 / 滚动条 / 隐藏；滚动条能直接拖', ja: 'トランスクリプトの余白：タイムライン / スクロールバー / 非表示。スクロールバーはドラッグでそのまま動かせます',
    en: 'Transcript gutter: timeline, scrollbar or hidden; drag the scrollbar to scroll',
  },
  {
    id: 'disp-mermaid',
    group: 'display',
    zh: '回复里的 ```mermaid 代码块直接画成字符图，/settings 里可关', ja: '返信内の ```mermaid フェンスは文字図として描画されます。切り替えは /settings',
    en: '```mermaid fences in replies are drawn as character diagrams; toggle in /settings',
  },
  {
    id: 'disp-whale-click',
    group: 'display',
    zh: '开始第一个任务前点鲸鱼冒爱心、唤醒睡着的它；闲置动作可在 /settings 关', ja: '最初のタスクの前にクジラをクリックするとハートと目覚めの反応があります。待機モーションは /settings で切り替え',
    en: 'Before your first task, click the whale for hearts and to wake it; idle moves toggle in /settings',
  },
  {
    id: 'disp-smooth',
    group: 'display',
    zh: '流式输出默认平滑打出（约 30fps）；嫌慢可在 /settings 关', ja: 'ストリーミング出力は既定で滑らかに表示されます（約 30fps）。遅く感じたら /settings でオフにできます',
    en: 'Streaming reveals smoothly by default (~30fps); turn it off in /settings',
  },
  {
    id: 'disp-terminal-images',
    group: 'display',
    zh: '终端不支持 Kitty/Sixel 时图片只显示文字信息；预览开关在 /settings', ja: 'Kitty/Sixel 非対応のターミナルでは画像はテキスト情報のみ表示されます。プレビュー切替は /settings',
    en: 'Without Kitty/Sixel, images show text only; the preview toggle lives in /settings',
  },

  // ── 避坑 ──────────────────────────────────────────────────
  {
    id: 'pit-cost-approx',
    group: 'pitfalls',
    zh: '底栏花费是估算值，仅供参考，以 DeepSeek 平台为准', ja: 'フッターのコストは概算です — 正式な値は DeepSeek プラットフォームを参照してください',
    en: 'The footer cost is an estimate — the DeepSeek platform is authoritative',
  },
  {
    id: 'pit-busy',
    group: 'pitfalls',
    zh: '回合运行中 /compact /model 会被拒绝，先 Ctrl+C', ja: '/compact と /model はターン実行中は拒否されます — 先に Ctrl+C',
    en: '/compact and /model refuse while working — Ctrl+C first',
  },
  {
    id: 'pit-esc',
    group: 'pitfalls',
    zh: '审批条 Esc=拒绝；问卷第 2 题起 Esc=上一题，Ctrl+C=取消整批', ja: '承認バーは Esc=拒否。質問は 2 問目以降 Esc=前の質問、Ctrl+C=バッチ全体をキャンセル',
    en: 'Esc rejects approvals; question batches use Esc for previous and Ctrl+C to cancel',
  },
  {
    id: 'pit-ctrl-c',
    group: 'pitfalls',
    zh: 'Ctrl+C 工作时先中断；中断卡住再按强制退出；空闲连按两次退出', ja: 'Ctrl+C は作業を中断します。止まったら再度押すと強制終了、アイドル時は 2 回で終了',
    en: 'Ctrl+C interrupts; press again if it stalls, double-tap when idle',
  },
  {
    id: 'pit-unknown-cmd',
    group: 'pitfalls',
    zh: '未知命令会作为普通消息发给模型', ja: '不明なコマンドは通常のメッセージとしてモデルに送信されます',
    en: 'Unknown commands are sent to the model as plain messages',
  },
  {
    id: 'pit-preset-lock',
    group: 'pitfalls',
    zh: '/preset 已开始的会话不可切换，新会话才生效', ja: '/preset は新しいセッションでのみ有効です（空のセッション限定）',
    en: '/preset only applies to new sessions (blank-only rule)',
  },
  {
    id: 'pit-update',
    group: 'pitfalls',
    zh: '/update 需 dsh --profile 方式启动', ja: '/update は dsh --profile での起動が必要です',
    en: '/update requires launching via dsh --profile',
  },
  {
    id: 'pit-reload-scope',
    group: 'pitfalls',
    zh: '/reload 不重读 cordis.yml 与全屏布局，改它们用 /restart', ja: '/reload は cordis.yml と全画面レイアウトを読み直しません — それらは /restart で反映',
    en: '/reload skips cordis.yml and fullscreen layout; use /restart for those',
  },
  {
    id: 'pit-restart-busy',
    group: 'pitfalls',
    zh: '/restart 回合运行中会被拒绝，先 Ctrl+C', ja: '/restart はターン実行中は拒否されます — 先に Ctrl+C',
    en: '/restart is refused while a turn runs — Ctrl+C first',
  },
  {
    id: 'pit-version-skew',
    group: 'pitfalls',
    zh: '提示版本错位时，按提示 npm install -g 对齐启动器', ja: 'バージョンの不一致が発生した場合は、npm install -g の指示に従ってランチャーを揃えてください',
    en: 'On version skew, follow the npm install -g hint to align the launcher',
  },
  {
    id: 'pit-drift',
    group: 'pitfalls',
    zh: 'logo ⚠ 提示 dsh 版本不符时，按提示 npm i -g @deepseek-ai/dsh 对齐', ja: 'ロゴが dsh のバージョン不一致を警告した場合は、npm i -g @deepseek-ai/dsh の指示に従って揃えてください',
    en: 'When the logo warns about dsh versions, follow the npm i -g @deepseek-ai/dsh hint',
  },
  {
    id: 'pit-mac',
    group: 'pitfalls',
    zh: 'macOS ⌘ 键需 iTerm2/kitty/WezTerm/ghostty/tmux', ja: 'macOS の ⌘ キーには iTerm2 / kitty / WezTerm / ghostty / tmux が必要です',
    en: 'macOS ⌘ needs iTerm2, kitty, WezTerm, ghostty, or tmux',
  },
  {
    id: 'pit-thinking',
    group: 'pitfalls',
    zh: '/thinking 开关不持久化，重启回默认', ja: '/thinking は再起動で既定に戻ります（永続化されません）',
    en: '/thinking does not persist across restarts',
  },
  {
    id: 'pit-minimal',
    group: 'pitfalls',
    zh: '内核「极简模式」预设不提供问卷。DSH 0.4 支持 /compact 压缩上下文。「极简界面」只改显示', ja: 'DSH 0.4 の Minimal プリセットは /compact に対応しますが、質問は提供しません。Minimal UI は表示のみを変えます',
    en: 'DSH 0.4 Minimal supports /compact but omits questionnaires. Minimal UI only changes the display',
  },
  {
    id: 'pit-mouse-mode',
    group: 'pitfalls',
    zh: '主界面鼠标需开 fullscreen；轨迹/resume 整屏页两种模式都带鼠标', ja: 'メインチャットのマウス操作にはフルスクリーンが必要です。軌跡や /resume などの全画面ページはどちらのモードでもマウスが使えます',
    en: 'Main-chat mouse needs fullscreen; full-page screens (trajectory, /resume) have it in both modes',
  },
  {
    id: 'pit-pnpm',
    group: 'pitfalls',
    zh: '需要 pnpm 10+（pnpm 9 会启动失败）', ja: 'pnpm 10 以上が必要です（pnpm 9 では起動に失敗します）',
    en: 'pnpm 10+ is required (pnpm 9 fails at startup)',
  },
  {
    id: 'pit-terminal',
    group: 'pitfalls',
    zh: '需要交互 TTY；推荐 Windows Terminal ≥110 列', ja: '対話型 TTY が必要です。Windows Terminal の 110 桁以上を推奨',
    en: 'An interactive TTY is required; try Windows Terminal ≥110 cols',
  },
  {
    id: 'pit-safe-mode',
    group: 'pitfalls',
    zh: 'dsh 异常退出会提示进入 dsh-tui safe：只读诊断 + 干净救援 profile', ja: 'dsh が異常終了すると dsh-tui safe への案内が表示されます。読み取り専用の診断とクリーンな救援プロファイルを提供します',
    en: 'When dsh exits badly, dsh-tui safe offers read-only diagnostics and a clean rescue profile',
  },
  {
    id: 'pit-effort-fallback',
    group: 'pitfalls',
    zh: '偏好的推理档当前模型没有时，自动就近降一级并弹提示说明', ja: '希望する推論強度が現在のモデルにない場合、最も近い下位の強度に自動で下がり、その旨を通知します',
    en: 'If the model lacks your preferred effort tier, it drops to the nearest lower one and says so',
  },
  {
    id: 'pit-selection-guard',
    group: 'pitfalls',
    zh: '选中高亮的内容被就地替换时，复制会被取消，避免复制到过期文本', ja: '選択中の内容がその場で置き換わるとコピーはキャンセルされ、古いテキストのコピーを防ぎます',
    en: 'If the text under your selection is replaced in place, the copy is cancelled',
  },
  {
    id: 'pit-tooltip-select',
    group: 'pitfalls',
    zh: '拖选转录文字时悬浮详情卡不会弹出，免得盖住要复制的格子', ja: 'トランスクリプトをドラッグ選択している間はホバーカードを表示せず、コピーする文字を隠しません',
    en: 'Hover cards stay hidden while you drag-select the transcript, so nothing covers the text you copy',
  },
]

/**
 * 启动随机轮换选择：每次启动随机取一条，让首屏每次都有新鲜感。
 * random 可注入以便测试固定（默认 Math.random）。
 */
export function pickRandomTip(random: () => number = Math.random): Tip {
  return TIPS[Math.floor(random() * TIPS.length)]!
}

/** 按分组取 tips（/tips 面板展示用，保持 TIPS 内顺序）。 */
export function tipsByGroup(group: TipGroup): Tip[] {
  return TIPS.filter(tip => tip.group === group)
}
