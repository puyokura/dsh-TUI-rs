/**
 * The Claude backend's own copy (B-3): every string this backend puts on
 * screen, in the languages the TUI ships, keyed as the host dictionary
 * happened to key them so the move stayed reviewable.
 *
 * Why a backend carries its own text (D2): the host's dictionary
 * (`src/i18n.ts`) is not readable from a backend, and a plugin must not be
 * able to pass itself off as first-party copy. The shape and the two rules
 * (`{{name}}` placeholders, `count` plurals) are shared
 * (`src/backends/shared/localized-text.ts`), so the mechanism cannot drift.
 *
 * The language is read live from the host (`BackendHost.locale`), installed
 * by `detect()`/`open()` and by `openClaudeSession`: a `/lang` switch
 * applies to the next string, exactly as `t()` behaved. Before any of those
 * run there is no host to ask, and the fallback is `zh` — the same
 * last-resort default `src/i18n.ts` documents for its own resolution order.
 */
import type { BackendLocale } from '../../agent/backend.js'
import type { ElicitationText } from '../shared/elicitation.js'
import { fillTemplate, pickLocalizedText, type LocalizedText, type TextParams } from '../shared/localized-text.js'
import { pickPlatformText } from '../shared/platform-text.js'

/**
 * Every string of this backend. `zh` and `en` are both required
 * (`scripts/verify-i18n.ts` checks the same invariants the host dictionary
 * gets: language completeness, placeholder parity, single-brace typos, and
 * that no key here is dead).
 */
const texts = {
  'claude-permission-denied': { zh: '{{tool}} 被权限规则拒绝', ja: '{{tool}} は権限ルールにより拒否されました', en: '{{tool}} was denied by a permission rule' },
  'claude-permission-denied-reason': { zh: '{{tool}} 被自动拒绝：{{reason}}', ja: '{{tool}} は自動的に拒否されました：{{reason}}', en: '{{tool}} was denied automatically: {{reason}}' },
  'claude-denied-reason': { zh: '拒绝原因：{{reason}}', ja: '拒否理由：{{reason}}', en: 'Denied: {{reason}}' },
  'claude-question-unreadable': { zh: '无法读取这次提问的内容，已拒绝', ja: 'この質問の内容が読み取れなかったため、拒否しました', en: 'The question could not be read and was declined' },
  'claude-always-rules-session': { zh: '允许，本次会话不再询问 {{rules}}', ja: 'はい、このセッションでは {{rules}} を今後確認しない', en: 'Yes, and don\'t ask again for {{rules}} this session' },
  'claude-always-rules-project': { zh: '允许，本项目不再询问 {{rules}}', ja: 'はい、このプロジェクトでは {{rules}} を今後確認しない', en: 'Yes, and don\'t ask again for {{rules}} in this project' },
  'claude-always-rules-user': { zh: '允许，所有项目都不再询问 {{rules}}', ja: 'はい、すべてのプロジェクトで {{rules}} を今後確認しない', en: 'Yes, and don\'t ask again for {{rules}} in any project' },
  'claude-always-accept-edits': { zh: '允许，本次会话自动接受编辑', ja: 'はい、このセッションでは編集を自動承認', en: 'Yes, and auto-accept edits this session' },
  'claude-always-mode': { zh: '允许，并切换到 {{mode}} 模式', ja: 'はい、{{mode}} モードに切り替え', en: 'Yes, and switch to {{mode}} mode' },
  'claude-always-directories': { zh: '允许，并允许访问 {{dirs}}', ja: 'はい、{{dirs}} へのアクセスを許可', en: 'Yes, and allow access to {{dirs}}' },
  'claude-plan-review-header': { zh: '计划评审', ja: '計画レビュー', en: 'Plan review' },
  'claude-plan-review-question': { zh: 'Claude 准备好了计划，要开始执行吗？', ja: 'Claude が計画を用意しました。実行を開始しますか？', en: 'Claude has a plan. Ready to start?' },
  'claude-plan-accept-edits': { zh: '批准，并自动接受编辑', ja: 'はい、編集を自動承認', en: 'Yes, and auto-accept edits' },
  'claude-plan-accept-edits-desc': { zh: '退出计划模式，之后的文件编辑不再逐个询问', ja: 'プランモードを終了し、以降のファイル編集は個別に確認しない', en: 'Leave plan mode; file edits no longer ask one by one' },
  'claude-plan-manual': { zh: '批准，编辑仍逐个确认', ja: 'はい、編集ごとに承認', en: 'Yes, and approve each edit' },
  'claude-plan-manual-desc': { zh: '退出计划模式，回到默认权限模式', ja: 'プランモードを終了し、既定の権限モードに戻る', en: 'Leave plan mode for the default permission mode' },
  'claude-plan-keep': { zh: '继续规划', ja: 'いいえ、計画を続ける', en: 'No, keep planning' },
  'claude-plan-keep-desc': { zh: '可在输入行写下要修改的地方', ja: '変更したい点を入力行に記入', en: 'Type what to change on the input row' },
  'claude-plan-approved': { zh: '计划已批准，开始执行', ja: '計画を承認しました。実行を開始します', en: 'Plan approved; starting' },
  'claude-plan-kept': { zh: '计划未批准，继续规划', ja: '計画は未承認です。計画を続けます', en: 'Plan not approved; planning continues' },
  'claude-model-unknown': { zh: 'Claude 没有模型 {{model}}（/model 查看可用模型）', ja: 'Claude にモデル {{model}} はありません（/model で確認）', en: 'Claude has no model {{model}} (see /model)' },
  'claude-mode-default': { zh: '默认', ja: '既定', en: 'Default' },
  'claude-mode-acceptEdits': { zh: '自动接受编辑', ja: '編集を自動承認', en: 'Accept edits' },
  'claude-mode-plan': { zh: '计划模式', ja: 'プランモード', en: 'Plan mode' },
  'claude-mode-auto': { zh: '自动审批', ja: '自動承認', en: 'Auto' },
  'claude-mode-dontAsk': { zh: '不询问', ja: '確認しない', en: "Don't ask" },
  'claude-mode-bypassPermissions': { zh: '跳过权限', ja: '権限をバイパス', en: 'Bypass permissions' },
  'claude-mode-desc-default': { zh: '默认：每个危险操作前都询问', ja: '既定：危険な操作の前に毎回確認', en: 'Default: asks before every risky action' },
  'claude-mode-desc-acceptEdits': { zh: '自动接受文件编辑，其他操作仍询问', ja: 'ファイル編集は自動承認、それ以外は確認', en: 'Auto-accepts file edits, still asks for the rest' },
  'claude-mode-desc-plan': { zh: '计划模式：只读，先出方案不动手', ja: 'プランモード：読み取り専用、実行前に案を提示', en: 'Plan mode: read-only, proposes before acting' },
  'claude-mode-desc-auto': { zh: '自动审批：由模型分类器判定', ja: '自動承認：モデルの分類器が判定', en: 'Auto: a model classifier decides' },
  'claude-mode-desc-dontAsk': { zh: '不询问：未预先批准的操作一律拒绝', ja: '確認しない：事前承認のない操作はすべて拒否', en: "Don't ask: anything not pre-approved is denied" },
  'claude-mode-desc-bypassPermissions': { zh: '跳过全部权限检查（谨慎使用）', ja: 'すべての権限チェックを省略（慎重に使用）', en: 'Skips every permission check (use with care)' },
  'claude-effort-low': { zh: '低', ja: '低', en: 'Low' },
  'claude-effort-medium': { zh: '中', ja: '中', en: 'Medium' },
  'claude-effort-high': { zh: '高', ja: '高', en: 'High' },
  'claude-effort-xhigh': { zh: '超高', ja: '超高', en: 'Extra high' },
  'claude-effort-max': { zh: '最高', ja: '最大', en: 'Max' },
  'claude-auth-failed-login': { zh: 'Claude 凭证仍被拒绝：用 /login 重新登录，或设置 ANTHROPIC_API_KEY、在终端运行 claude login', ja: 'Claude の認証情報が引き続き拒否されています：/login で再ログインするか、ANTHROPIC_API_KEY を設定するか、ターミナルで claude login を実行してください', en: 'Claude still refuses the credential: sign in again with /login, set ANTHROPIC_API_KEY, or run `claude login` in a terminal' },
  'claude-auth-reconnected': { zh: '凭证已刷新并重新连接同一会话，请重发上一条消息', ja: '認証情報を更新し、同じセッションに再接続しました。最後のメッセージを再送してください', en: 'Credential renewed and the same session reconnected; send your last message again' },
  'claude-auth-refresh-failed': { zh: '刷新 Claude 凭证失败{{detail}}（可用 /login 重新登录）', ja: 'Claude の認証情報の更新に失敗しました{{detail}}（/login で再ログインできます）', en: 'Renewing the Claude credential failed{{detail}} (sign in again with /login)' },
  'claude-channel-token-missing': {
    zh: '渠道 {{name}}（{{host}}）指向自定义端点，但没有可用的 token，已拒绝启动，以免向中转端点发送不带凭据的请求。请在 /channel → 管理渠道 里补上 token，或换一个渠道后重试。', ja: 'チャネル {{name}}（{{host}}）はカスタムエンドポイントを指していますが、利用可能なトークンがありません。認証情報のないリクエストを中継エンドポイントへ送信しないため、セッションを開始しませんでした。/channel → チャネル管理 でトークンを追加するか、別のチャネルに切り替えてから再試行してください。',
    en: 'Channel {{name}} ({{host}}) points at a custom endpoint but has no usable token, so the session was not started (no unauthenticated requests to a relay). Add a token under /channel → Manage channels, or switch to another channel, then retry.',
  },
  'claude-channel-helper-conflict': {
    zh: 'settings.json 配置了 apiKeyHelper，与当前渠道冲突：它生成的 x-api-key 会随请求发到渠道端点。请从 settings.json 删掉 apiKeyHelper，或在 /channel 里停用该渠道后再启动。', ja: 'settings.json に apiKeyHelper が設定されており、現在のチャネルと競合しています：生成される x-api-key がチャネルのエンドポイントへ送信されます。settings.json から apiKeyHelper を削除するか、/channel でこのチャネルを無効にしてから再試行してください。',
    en: 'settings.json sets apiKeyHelper, which conflicts with the active channel: the x-api-key it produces would be sent to the channel endpoint. Remove apiKeyHelper from settings.json, or deactivate the channel in /channel, then retry.',
  },
  'claude-channel-token-write-failed': { zh: '渠道 token 未能保存，请检查凭据库后重试', ja: 'チャネルのトークンを保存できませんでした。認証情報ストアを確認して再試行してください', en: 'The channel token could not be saved; check the credential store and try again' },
  'claude-auth-refresh-status': { zh: ' · HTTP {{status}}', ja: ' · HTTP {{status}}', en: ' · HTTP {{status}}' },
  'claude-auth-reconnect-failed': { zh: '重新连接 Claude 会话失败；可用 /login 重新登录', ja: 'Claude セッションへの再接続に失敗しました。/login で再ログインできます', en: 'Reconnecting the Claude session failed; sign in again with /login' },
  'claude-auth-reconnect-deferred': { zh: '当前回合结束后再用新凭证重新连接', ja: '現在のターンが終わったら、新しい認証情報で再接続します', en: 'Reconnecting with the new credential once the current turn ends' },
  'claude-auth-reconnect-forced': { zh: '等待当前回合结束超时，现在重新连接，正在运行的回合会被中断', ja: 'ターンが時間内に終わらなかったため、今すぐ再接続します。実行中のターンは中断されます', en: 'The turn did not finish in time; reconnecting now, which interrupts the running turn' },
  'claude-auth-inputs-dropped': { zh: '重新连接失败，{{n}} 条尚未开始的消息未能送达', ja: '再接続に失敗しました。まだ開始していなかった {{n}} 件のメッセージは送信されませんでした', en: 'Reconnecting failed; {{n}} message(s) that had not started were not delivered' },
  'claude-auth-route': { zh: '未使用订阅登录：{{route}}', ja: 'サブスクリプションのログインは未使用：{{route}}', en: 'Subscription sign-in not used: {{route}}' },
  'claude-route-custom-endpoint': { zh: '自定义端点 {{host}}（ANTHROPIC_BASE_URL）', ja: 'カスタムエンドポイント {{host}}（ANTHROPIC_BASE_URL）', en: 'custom endpoint {{host}} (ANTHROPIC_BASE_URL)' },
  'claude-route-custom-oauth': { zh: '自定义 OAuth 部署', ja: 'カスタム OAuth デプロイ', en: 'custom OAuth deployment' },
  'claude-route-unix-socket': { zh: 'Unix 套接字（ANTHROPIC_UNIX_SOCKET）', ja: 'Unix ソケット（ANTHROPIC_UNIX_SOCKET）', en: 'Unix socket (ANTHROPIC_UNIX_SOCKET)' },
  'claude-route-gateway': { zh: '云网关', ja: 'クラウドゲートウェイ', en: 'cloud gateway' },
  'claude-route-api-key-helper': { zh: '设置中的 apiKeyHelper', ja: '設定の apiKeyHelper', en: 'apiKeyHelper in settings' },
  'claude-route-settings-unreadable': { zh: '无法读取 Claude 设置，无法确认连接方式', ja: 'Claude の設定を読み取れないため、接続方法を確認できません', en: 'Claude settings could not be read, so the connection route is unknown' },
  'claude-auth-source': { zh: '凭证来源：{{source}}', ja: '認証情報：{{source}}', en: 'Credential: {{source}}' },
  'claude-auth-source-channel': { zh: '渠道配置', ja: 'チャネル設定', en: 'Channel configuration' },
  'claude-auth-channel-active': { zh: '当前会话使用渠道连接；请在 /channel 管理凭据', ja: 'このセッションはチャネル接続を使用しています。認証情報は /channel で管理してください', en: 'This session uses a channel connection; manage its credentials in /channel' },
  'claude-auth-missing-hint': { zh: '未找到 Claude 凭证：用 /login 登录 anthropic，或设置 ANTHROPIC_API_KEY、在终端运行 claude login', ja: 'Claude の認証情報が見つかりません：/login で anthropic にログインするか、ANTHROPIC_API_KEY を設定するか、ターミナルで `claude login` を実行してください', en: 'No Claude credential found: sign in to anthropic with /login, set ANTHROPIC_API_KEY, or run `claude login` in a terminal' },
  'claude-auth-cli': { zh: 'CLI 报告 · apiKeySource：{{source}} · tokenSource：{{token}}', ja: 'CLI 報告 · apiKeySource：{{source}} · tokenSource：{{token}}', en: 'CLI reports · apiKeySource: {{source}} · tokenSource: {{token}}' },
  'claude-auth-source-dsh-auth': { zh: 'dsh-auth anthropic 登录', ja: 'dsh-auth anthropic ログイン', en: 'dsh-auth anthropic sign-in' },
  'claude-auth-source-dsh-auth-expires': { zh: 'dsh-auth anthropic 登录（令牌到期 {{time}}）', ja: 'dsh-auth anthropic ログイン（トークン期限 {{time}}）', en: 'dsh-auth anthropic sign-in (token expires {{time}})' },
  'claude-auth-source-cloud': { zh: '云厂商 {{provider}}（环境变量）', ja: 'クラウドプロバイダー {{provider}}（環境変数）', en: 'Cloud provider {{provider}} (environment)' },
  'claude-auth-source-claude-login': { zh: '本机 claude login', ja: 'ローカルの `claude login`', en: 'Local `claude login`' },
  'claude-auth-account': { zh: '账户：{{account}}', ja: 'アカウント：{{account}}', en: 'Account: {{account}}' },
  'claude-side-query-empty': { zh: '会话还没有保存任何对话，暂无内容可问', ja: 'セッションに保存済みの会話がまだないため、質問できません', en: 'The session has no saved conversation to ask about yet' },
  'claude-side-query-no-answer': { zh: '没有得到回答', ja: '回答は得られませんでした', en: 'No answer was received' },
  'claude-process-exited': { zh: 'Claude 进程已退出：{{reason}}', ja: 'Claude プロセスが終了しました：{{reason}}', en: 'The Claude process exited: {{reason}}' },
  'claude-process-ended': { zh: '会话流已结束', ja: 'セッションストリームが終了しました', en: 'the session stream ended' },
  'claude-cancel-forced': { zh: '中断 30 秒未得到确认，已强制结束本回合', ja: '30秒以内に中断が確認できなかったため、このターンを強制終了しました', en: 'The interrupt was not confirmed within 30s; the turn was force-closed' },
  'claude-version-drift': { zh: 'Claude CLI {{version}} 未经本版 dsh-tui 验证（已验证：{{validated}}），继续运行', ja: 'Claude CLI {{version}} はこのバージョンの dsh-tui では未検証です（検証済み：{{validated}}）。続行します', en: 'Claude CLI {{version}} is not validated with this dsh-tui (validated: {{validated}}); continuing' },
  'claude-sdk-drift': { zh: 'Claude Agent SDK {{version}} 与验证版本 {{validated}} 不一致，继续运行', ja: 'Claude Agent SDK {{version}} は検証済みバージョン {{validated}} と異なります。続行します', en: 'Claude Agent SDK {{version}} differs from the validated {{validated}}; continuing' },
  'claude-sdk-missing': { zh: '未安装 Claude Agent SDK：在 dsh-tui 安装目录运行 pnpm add @anthropic-ai/claude-agent-sdk@{{version}}', ja: 'Claude Agent SDK がインストールされていません：dsh-tui のインストールディレクトリで pnpm add @anthropic-ai/claude-agent-sdk@{{version}} を実行してください', en: 'The Claude Agent SDK is not installed: run pnpm add @anthropic-ai/claude-agent-sdk@{{version}} in the dsh-tui install directory' },
  // Optional second line of the SDK-missing hint.
  'claude-sdk-missing-found-cli': { zh: '已发现本机 Claude Code {{version}}（{{path}}）', ja: 'ローカルの Claude Code {{version}}（{{path}}）を検出しました', en: 'Found a local Claude Code {{version}} ({{path}})' },
  'claude-sdk-missing-found-cli-path': { zh: '已发现本机 Claude Code：{{path}}', ja: 'ローカルの Claude Code を検出しました：{{path}}', en: 'Found a local Claude Code: {{path}}' },
  'claude-resume-not-found': { zh: '本机 Claude 会话库中没有会话 {{id}}', ja: 'ローカルのセッションストアに Claude セッション {{id}} はありません', en: 'No Claude session {{id}} in the local session store' },
  'claude-rewind-files-unavailable': { zh: '该会话没有可用的文件检查点', ja: 'このセッションには利用可能なファイルチェックポイントがありません', en: 'No file checkpoints are available for this session' },
  'claude-fork-empty': { zh: '会话还没有保存任何消息，无可分叉的内容', ja: 'フォークできる内容がまだありません。セッションに保存されたメッセージがありません', en: 'Nothing to fork yet — the session has no saved messages' },
  'claude-task-unnamed': { zh: '任务 {{id}}（标题未恢复）', ja: 'タスク {{id}}（タイトルを復元できませんでした）', en: 'Task {{id}} (subject not recovered)' },
  'claude-task-output-refused': { zh: '不读取任务 {{id}} 的输出：路径不在 Claude 的目录内', ja: 'タスク {{id}} の出力は読み取りません：パスが Claude のディレクトリ外です', en: 'Not reading the output of task {{id}}: the path is outside the Claude directories' },
  'claude-task-output-missing': { zh: '任务 {{id}} 的输出文件还不存在', ja: 'タスク {{id}} の出力ファイルはまだ存在しません', en: 'The output file of task {{id}} does not exist yet' },
  'claude-task-output-unknown': { zh: '任务 {{id}} 没有报告输出文件', ja: 'タスク {{id}} は出力ファイルを報告していません', en: 'Task {{id}} reported no output file' },
  'claude-transcript-missing': { zh: '找不到会话 {{id}} 的转录文件', ja: 'セッション {{id}} のトランスクリプトファイルが見つかりません', en: 'The transcript file of session {{id}} was not found' },
  'claude-transcript-too-large': { zh: '会话转录超过 {{mb}} MB，不读取', ja: 'セッションのトランスクリプトが {{mb}} MB を超えているため読み取りません', en: 'The session transcript is larger than {{mb}} MB; not reading it' },
  'claude-rewind-not-found': { zh: '该消息不在会话已保存的对话链中', ja: 'そのメッセージはセッションに保存された会話にありません', en: 'That message is not in the session\'s saved conversation' },
  'claude-images-too-many': { zh: '一条消息最多附 {{n}} 张图片', ja: '1 件のメッセージに添付できる画像は最大 {{n}} 枚です', en: 'A message carries at most {{n}} images' },
  'claude-images-too-large': { zh: '这条消息的图片合计超过 {{mb}} MB', ja: 'このメッセージの画像の合計が {{mb}} MB を超えています', en: 'The images of this message exceed {{mb}} MB together' },
  'claude-image-too-large': { zh: '图片 {{name}} 超过 {{mb}} MB', ja: '画像 {{name}} が {{mb}} MB を超えています', en: 'The image {{name}} exceeds {{mb}} MB' },
  'claude-image-type-refused': { zh: 'Claude 不接受图片 {{name}} 的格式（{{type}}）', ja: 'Claude は画像 {{name}} の形式（{{type}}）に対応していません', en: 'Claude does not take the format of {{name}} ({{type}})' },
  'claude-image-unreadable': { zh: '无法读取图片 {{name}}：{{err}}', ja: '画像 {{name}} を読み込めませんでした：{{err}}', en: 'The image {{name}} could not be read: {{err}}' },
  'claude-image-gone': { zh: '暂存的图片已不在内存中，请重新粘贴', ja: '一時保存した画像はメモリ上にないため、もう一度貼り付けてください', en: 'the staged image is no longer in memory; paste it again' },
  'claude-session-closed': { zh: 'Claude 会话已关闭', ja: 'Claude セッションが閉じています', en: 'The Claude session is closed' },
  'claude-start-timeout': { zh: 'Claude CLI 未在时限内完成启动握手', ja: 'Claude CLI が時間内に起動ハンドシェイクを完了しませんでした', en: 'The Claude CLI did not finish its start handshake in time' },
  'claude-start-mode-downgraded': { zh: '设置中的权限模式 {{mode}} 需在 /permission 里显式选择，本会话先以 default 启动', ja: '設定の権限モード {{mode}} は /permission で明示的に選択する必要があります。このセッションは default で起動します', en: 'The configured permission mode {{mode}} needs an explicit choice in /permission; this session starts in default' },
  'claude-start-mode-env': { zh: '权限模式由 DSH_TUI_CLAUDE_PERMISSION_MODE 指定：{{mode}}', ja: '権限モードは DSH_TUI_CLAUDE_PERMISSION_MODE で指定されています：{{mode}}', en: 'Permission mode set by DSH_TUI_CLAUDE_PERMISSION_MODE: {{mode}}' },
  'claude-start-mode-env-ignored': { zh: '已忽略 DSH_TUI_CLAUDE_PERMISSION_MODE={{mode}}（只接受 default/acceptEdits/plan/dontAsk/bypassPermissions）', ja: 'DSH_TUI_CLAUDE_PERMISSION_MODE={{mode}} を無視しました（default/acceptEdits/plan/dontAsk/bypassPermissions のみ受け付けます）', en: 'Ignored DSH_TUI_CLAUDE_PERMISSION_MODE={{mode}} (accepts default/acceptEdits/plan/dontAsk/bypassPermissions)' },
  'claude-start-mode-bypass-not-carried': { zh: '上次的「跳过权限」不会带到新会话，本会话照常审批；可用 /permission 重新开启', ja: '前回の「権限バイパス」は新しいセッションに引き継がれず、このセッションでは通常通り承認します。/permission で再度有効にできます', en: 'Bypass permissions from the last session is not carried into a new one; approvals are on. Turn it back on with /permission' },
  'claude-input-refused': { zh: 'Claude 拒绝了这条输入', ja: 'Claude はこの入力を拒否しました', en: 'Claude refused this input' },
  'claude-assistant-error': { zh: 'Claude 错误：{{error}}', ja: 'Claude エラー：{{error}}', en: 'Claude error: {{error}}' },
  'claude-api-retry': { zh: 'API 重试 {{attempt}}/{{max}}{{detail}}…', ja: 'API 再試行 {{attempt}}/{{max}}{{detail}}…', en: 'API retry {{attempt}}/{{max}}{{detail}}…' },
  'claude-api-retry-status': { zh: ' · HTTP {{status}}', ja: ' · HTTP {{status}}', en: ' · HTTP {{status}}' },
  'claude-notification-turn': { zh: '后台任务完成，模型继续处理', ja: 'バックグラウンドタスクが完了しました。モデルは処理を続けます', en: 'A background task finished; the model continues' },
  'claude-model-fallback': { zh: '{{original}} 拒绝了这次请求{{category}}，已改用 {{model}} 重试（本会话之后都用它）', ja: '{{original}} がこのリクエストを拒否しました{{category}}。{{model}} で再試行しました（このセッションは以降 {{model}} を使用）', en: '{{original}} declined this request{{category}}; retried on {{model}} (the session continues on it)' },
  'claude-model-fallback-local': { zh: '一个子任务改由 {{model}} 回答（{{original}} 拒绝了它），会话模型不变', ja: 'サブタスクは {{model}} が回答しました（{{original}} が拒否）。セッションのモデルは変わりません', en: 'A side task was answered by {{model}} ({{original}} declined it); the session model is unchanged' },
  'claude-model-refused': { zh: '{{model}} 拒绝了这次请求{{category}}，没有可用的回退模型', ja: '{{model}} がこのリクエストを拒否しました{{category}}。利用できるフォールバックモデルがありません', en: '{{model}} declined this request{{category}} and no fallback model is available' },
  'claude-writes-lost-transcript': { zh: '磁盘写入失败（{{code}}）：会话记录没能保存，重开或恢复时可能缺少这部分内容', ja: 'ディスクへの書き込みに失敗しました（{{code}}）：セッション記録を保存できず、開き直すときや再開時にこの部分が欠ける可能性があります', en: 'A disk write failed ({{code}}): the session transcript was not saved and may miss this part when reopened or resumed' },
  'claude-writes-lost-config': { zh: '磁盘写入失败（{{code}}）：Claude 的全局配置没能保存', ja: 'ディスクへの書き込みに失敗しました（{{code}}）：Claude のグローバル設定を保存できませんでした', en: 'A disk write failed ({{code}}): the Claude global config was not saved' },
  'claude-refusal-category-suffix': { zh: '（类别：{{category}}）', ja: '（カテゴリ：{{category}}）', en: ' (category: {{category}})' },
  'claude-rate-limit-warning': { zh: '订阅用量接近{{window}}上限（{{percent}}%）{{resets}}', ja: '{{window}} の利用上限に近づいています（{{percent}}%）{{resets}}', en: 'Approaching the {{window}} usage limit ({{percent}}%){{resets}}' },
  'claude-rate-limit-rejected': { zh: '已达到{{window}}用量上限{{resets}}', ja: '{{window}} の利用上限に達しました{{resets}}', en: 'The {{window}} usage limit is reached{{resets}}' },
  'claude-rate-limit-resets': { zh: '，{{time}}重置', ja: ' — {{time}} にリセット', en: ' — resets {{time}}' },
  'claude-rate-limit-in': { zh: '{{duration}}后', ja: '{{duration}} 後', en: 'in {{duration}}' },
  'claude-auth-status-error': { zh: 'Claude 认证出错：{{error}}', ja: 'Claude の認証エラー：{{error}}', en: 'Claude authentication error: {{error}}' },
  'claude-memory-recalled': { zh: '已回忆 {{count}} 条记忆', ja: '{{count}} 件の記憶を参照しました', en: { one: 'Recalled {{count}} memory', other: 'Recalled {{count}} memories' } },
  'claude-memory-synthesized': { zh: '已从记忆中归纳相关上下文', ja: '関連する記憶の要約を参照しました', en: 'Recalled a summary of relevant memories' },
  'claude-activity-thinking': { zh: '思考中', ja: '思考中', en: 'Thinking' },
  'claude-activity-waiting': { zh: '等待确认', ja: '承認待ち', en: 'Waiting for approval' },
  'claude-activity-done': { zh: '完成', ja: '完了', en: 'Done' },
  'claude-activity-done-tools': { zh: '完成 · {{count}} 个工具', ja: '完了 · ツール {{count}} 個', en: { one: 'Done · 1 tool', other: 'Done · {{count}} tools' } },
  'claude-refusal-header': { zh: '模型拒绝', ja: 'モデルが拒否', en: 'Model declined' },
  'claude-refusal-question': { zh: '{{model}} 拒绝了这次请求，要换模型重试吗？', ja: '{{model}} がこのリクエストを拒否しました。別のモデルで再試行しますか？', en: '{{model}} declined this request. Retry on another model?' },
  'claude-refusal-this-model': { zh: '当前模型', ja: '現在のモデル', en: 'The current model' },
  'claude-refusal-retry': { zh: '用 {{model}} 重试', ja: '{{model}} で再試行', en: 'Retry on {{model}}' },
  'claude-refusal-retry-desc': { zh: '本次请求改由回退模型回答', ja: 'このリクエストにはフォールバックモデルが回答します', en: 'The fallback model answers this request' },
  'claude-refusal-cancel': { zh: '取消', ja: 'キャンセル', en: 'Cancel' },
  'claude-refusal-cancel-desc': { zh: '保留拒绝结果，结束本回合', ja: '拒否結果を保持してターンを終了', en: 'Keep the refusal and end the turn' },
  'claude-refusal-category': { zh: '拒绝类别：{{category}}', ja: '拒否カテゴリ：{{category}}', en: 'Refusal category: {{category}}' },
  'claude-doctor-cli': { zh: 'Claude CLI: {{path}}（{{source}}）· 版本 {{version}}', ja: 'Claude CLI：{{path}}（{{source}}）· バージョン {{version}}', en: 'Claude CLI: {{path}} ({{source}}) · version {{version}}' },
  'claude-doctor-bundled': { zh: 'SDK 自带二进制', ja: 'SDK 同梱バイナリ', en: 'SDK bundled binary' },
  'claude-doctor-sdk': { zh: 'Claude Agent SDK {{version}}（已验证 {{validated}}）', ja: 'Claude Agent SDK {{version}}（検証済み {{validated}}）', en: 'Claude Agent SDK {{version}} (validated {{validated}})' },
  'claude-doctor-mode': { zh: '起始权限模式: {{mode}}（来源 {{source}}）', ja: '開始時の権限モード：{{mode}}（{{source}} 由来）', en: 'Start permission mode: {{mode}} (from {{source}})' },

  // ── MCP elicitation → questionnaire (the flow is shared; the copy is this
  //    backend's own, per D2 — see src/backends/shared/elicitation.ts) ──
  'elicit-skip': { zh: '跳过', ja: 'スキップ', en: 'Skip' },
  'elicit-skip-desc': { zh: '这一项不填', ja: 'この項目は空欄のままにする', en: 'Leave this field empty' },
  'elicit-optional': { zh: '{{title}}（可选）', ja: '{{title}}（任意）', en: '{{title}} (optional)' },
  'elicit-yes': { zh: '是', ja: 'はい', en: 'Yes' },
  'elicit-no': { zh: '否', ja: 'いいえ', en: 'No' },
  'elicit-send': { zh: '发送', ja: '送信', en: 'Send' },
  'elicit-send-desc': { zh: '把这些回答交给 MCP 服务器', ja: 'これらの回答を MCP サーバーに渡す', en: 'Give these answers to the MCP server' },
  'elicit-decline': { zh: '拒绝', ja: '拒否', en: 'Decline' },
  'elicit-decline-desc': { zh: '不提供，告诉服务器你拒绝了', ja: '提供せず、拒否したことをサーバーに通知', en: 'Provide nothing; tell the server you declined' },
  'elicit-confirm': { zh: '把回答发送给 MCP 服务器 {{server}}？', ja: '回答を MCP サーバー {{server}} に送信しますか？', en: 'Send your answers to the MCP server {{server}}?' },
  'elicit-invalid': { zh: '请重新填写：{{reason}}', ja: 'もう一度回答してください：{{reason}}', en: 'Please answer again: {{reason}}' },
  'elicit-invalid-required': { zh: '这一项必填', ja: 'この項目は必須です', en: 'this field is required' },
  'elicit-invalid-choice': { zh: '请选择一项', ja: 'いずれかの選択肢を選んでください', en: 'pick one of the options' },
  'elicit-invalid-number': { zh: '需要一个数字', ja: '数値を入力してください', en: 'a number is expected' },
  'elicit-invalid-integer': { zh: '需要一个整数', ja: '整数を入力してください', en: 'a whole number is expected' },
  'elicit-invalid-min': { zh: '不能小于 {{min}}', ja: '{{min}} 以上にしてください', en: 'must be at least {{min}}' },
  'elicit-invalid-max': { zh: '不能大于 {{max}}', ja: '{{max}} 以下にしてください', en: 'must be at most {{max}}' },
  'elicit-invalid-min-length': { zh: '至少 {{n}} 个字符', ja: '{{n}} 文字以上', en: 'at least {{n}} characters' },
  'elicit-invalid-max-length': { zh: '至多 {{n}} 个字符', ja: '{{n}} 文字以下', en: 'at most {{n}} characters' },
  'elicit-invalid-min-items': { zh: '至少选 {{n}} 项', ja: '{{n}} 件以上選択してください', en: 'pick at least {{n}}' },
  'elicit-invalid-max-items': { zh: '至多选 {{n}} 项', ja: '{{n}} 件以下選択してください', en: 'pick at most {{n}}' },
  'elicit-invalid-email': { zh: '需要一个邮箱地址', ja: 'メールアドレスを入力してください', en: 'an email address is expected' },
  'elicit-invalid-uri': { zh: '需要一个完整的网址（URI）', ja: '完全な URI を入力してください', en: 'a full URI is expected' },
  'elicit-invalid-date': { zh: '需要日期（YYYY-MM-DD）', ja: '日付を入力してください（YYYY-MM-DD）', en: 'a date is expected (YYYY-MM-DD)' },
  'elicit-invalid-date-time': { zh: '需要日期时间（ISO 8601）', ja: '日時を入力してください（ISO 8601）', en: 'a date and time is expected (ISO 8601)' },
  'elicit-invalid-pattern': { zh: '格式不符合要求', ja: '形式が一致しません', en: 'the format does not match' },
  'elicit-invalid-json': { zh: '需要 JSON 形式的值', ja: 'JSON 形式の値を入力してください', en: 'a JSON value is expected' },
  'elicit-kind-number': { zh: '数字', ja: '数値', en: 'number' },
  'elicit-kind-integer': { zh: '整数', ja: '整数', en: 'whole number' },
  'elicit-hint-range': { zh: '{{kind}}，{{min}}–{{max}}', ja: '{{kind}}、{{min}}–{{max}}', en: '{{kind}}, {{min}}–{{max}}' },
  'elicit-hint-min': { zh: '{{kind}}，不小于 {{min}}', ja: '{{kind}}、{{min}} 以上', en: '{{kind}}, at least {{min}}' },
  'elicit-hint-max': { zh: '{{kind}}，不大于 {{max}}', ja: '{{kind}}、{{max}} 以下', en: '{{kind}}, at most {{max}}' },
  'elicit-hint-json': { zh: '以 JSON 形式输入', ja: 'JSON 形式で入力してください', en: 'enter it as JSON' },
  'elicit-hint-format': { zh: '格式：{{format}}', ja: '形式：{{format}}', en: 'format: {{format}}' },
  'elicit-url-notice': { zh: 'MCP 服务器 {{server}} 请你在浏览器中打开：{{url}}', ja: 'MCP サーバー {{server}} が次の URL をブラウザで開くよう求めています：{{url}}', en: 'The MCP server {{server}} asks you to open: {{url}}' },
  'elicit-url-question': { zh: 'MCP 服务器 {{server}} 需要你在浏览器中完成一步', ja: 'MCP サーバー {{server}} がブラウザでの操作を求めています', en: 'The MCP server {{server}} needs you to finish a step in the browser' },
  'elicit-url-detail': { zh: '打开下面的链接完成后选「继续」；完成时服务器也可能自动关闭这个面板', ja: '以下のリンクを開き、「続行」を選択してください。完了時にサーバーがこのパネルを閉じる場合があります。', en: 'Open the link below, then choose Continue; the server may also close this panel when it is done' },
  'elicit-url-accept': { zh: '继续（已打开链接）', ja: '続行（リンクを開いた）', en: 'Continue (link opened)' },
  'elicit-url-accept-desc': { zh: '告诉服务器你同意并已打开链接', ja: '同意してリンクを開いたことをサーバーに通知', en: 'Tell the server you agreed and opened the link' },
  'elicit-url-complete': { zh: 'MCP 服务器 {{server}} 确认已完成', ja: 'MCP サーバー {{server}} が完了を確認しました', en: 'The MCP server {{server}} confirmed it is done' },
  'elicit-url-missing': { zh: 'MCP 服务器 {{server}} 请求打开链接却没有给出网址，已拒绝', ja: 'MCP サーバー {{server}} がリンクを開くよう求めましたが URL がないため拒否しました', en: 'The MCP server {{server}} asked to open a link but gave none; declined' },
  'elicit-unsupported': { zh: 'MCP 服务器 {{server}} 的请求（{{mode}}）无法在此显示，已拒绝', ja: 'MCP サーバー {{server}} の要求（{{mode}}）はここに表示できないため拒否しました', en: 'The request of the MCP server {{server}} ({{mode}}) cannot be shown here; declined' },
  // ── Channel-connection notices this backend owns alone: the host keeps no
  //    copy (claude's `backend.ts` is their only renderer), so they are not
  //    part of the platform copy below. ──
  'channel-conn-settings-mismatch': {
    zh: 'settings.json 的 ANTHROPIC_BASE_URL 与当前渠道 {{name}} 不一致；本会话按渠道配置连接（settings.json 不改，直接运行 claude 时仍按它）', ja: 'settings.json の ANTHROPIC_BASE_URL が現在のチャネル {{name}} と一致しません。このセッションはチャネルの設定で接続します（settings.json は変更しないため、claude を直接実行するとそちらが使われます）',
    en: 'The ANTHROPIC_BASE_URL in settings.json differs from the active channel {{name}}; this session connects as the channel says (settings.json is left as is for running claude directly)',
  },
  'channel-conn-creds-superseded': {
    zh: '本会话使用渠道凭据，settings.json 里的 {{keys}} 本次不生效（settings.json 不改，直接运行 claude 时仍会用到）', ja: 'このセッションはチャネルの認証情報を使用します。settings.json の {{keys}} は今回は適用されません（settings.json は変更しないため、claude を直接実行すると使われます）',
    en: 'This session uses the channel credential; {{keys}} from settings.json do not apply (settings.json is left as is for running claude directly)',
  },
  // ── Strings this backend shares with platform surfaces the host also
  //    renders (the status line's rate-limit window, /doctor, rename and
  //    rewind outcomes). They are not a copy kept here any more: the values
  //    come from the one source in the neutral seam
  //    (`src/backends/shared/platform-text.ts`), which the host dictionary
  //    reads too, so the two sides cannot drift apart. D2 is unchanged for a
  //    third-party contribution — it still cannot read the host dictionary,
  //    and the seam is out of reach from the layers a contribution occupies. ──
  ...pickPlatformText([
    'doctor-unknown',
    'rewind-first-message',
    'rename-failed',
    'rename-usage',
    'status-rate-limit-five-hour',
    'status-rate-limit-seven-day',
  ]),
} as const satisfies Record<string, { readonly zh: LocalizedText; readonly en: LocalizedText; readonly ja: LocalizedText }>

/** Read-only view of {@link texts} for audits (scripts/verify-i18n.ts and the
 *  backend's own gates), mirroring `i18nDict` on the host side. */
export const claudeTexts: Readonly<Record<string, { readonly zh: LocalizedText; readonly en: LocalizedText; readonly ja: LocalizedText }>> = texts

/** A key of {@link texts}; a typo is a compile error. */
export type ClaudeTextKey = keyof typeof texts

/** Values substituted into a string of {@link texts}. */
export type ClaudeTextParams = TextParams

/** Where the live language comes from: the host, in production. */
let localeSource: () => BackendLocale = () => 'zh'

/** Install the language source (`BackendHost.locale`). Called on every
 *  `detect()`/`open()`/`openClaudeSession()`, so a session started after a
 *  `/lang` switch writes in the new language. */
export function installClaudeLocale(source: () => BackendLocale): void {
  localeSource = source
}

/** The language this backend is writing in right now. */
export function claudeLocale(): BackendLocale {
  return localeSource()
}

/**
 * The raw template of one key in the active language, without substitution:
 * the elicitation flow fills its own placeholders
 * (see {@link claudeElicitationText}). A key with no text in this language
 * renders as the key itself, so a typo is visible rather than blank.
 * `params.count` still picks the plural form: whoever passes it is the one
 * that knows the number (the elicitation callers pass none).
 */
export function claudeTemplate(key: ClaudeTextKey, params: ClaudeTextParams = {}): string {
  const locale = localeSource()
  return pickLocalizedText(texts[key][locale], locale, params) ?? key
}

/** One string of this backend in the active language. */
export function claudeText(key: ClaudeTextKey, params: ClaudeTextParams = {}): string {
  return fillTemplate(claudeTemplate(key, params), params)
}

/**
 * The elicitation copy of one flow, in the language showing when the flow
 * opens: the option labels of a flow are fixed then, because answers are
 * matched against the strings the panel showed (a language switch meanwhile
 * must not turn a valid answer into a mismatch).
 */
export function claudeElicitationText(): ElicitationText {
  return {
    skip: claudeTemplate('elicit-skip'),
    skipDesc: claudeTemplate('elicit-skip-desc'),
    yes: claudeTemplate('elicit-yes'),
    no: claudeTemplate('elicit-no'),
    send: claudeTemplate('elicit-send'),
    sendDesc: claudeTemplate('elicit-send-desc'),
    decline: claudeTemplate('elicit-decline'),
    declineDesc: claudeTemplate('elicit-decline-desc'),
    confirm: claudeTemplate('elicit-confirm'),
    optional: claudeTemplate('elicit-optional'),
    invalid: claudeTemplate('elicit-invalid'),
    invalidChoice: claudeTemplate('elicit-invalid-choice'),
    invalidRequired: claudeTemplate('elicit-invalid-required'),
    invalidNumber: claudeTemplate('elicit-invalid-number'),
    invalidInteger: claudeTemplate('elicit-invalid-integer'),
    invalidMin: claudeTemplate('elicit-invalid-min'),
    invalidMax: claudeTemplate('elicit-invalid-max'),
    invalidMinLength: claudeTemplate('elicit-invalid-min-length'),
    invalidMaxLength: claudeTemplate('elicit-invalid-max-length'),
    invalidMinItems: claudeTemplate('elicit-invalid-min-items'),
    invalidMaxItems: claudeTemplate('elicit-invalid-max-items'),
    invalidJson: claudeTemplate('elicit-invalid-json'),
    invalidEmail: claudeTemplate('elicit-invalid-email'),
    invalidUri: claudeTemplate('elicit-invalid-uri'),
    invalidDate: claudeTemplate('elicit-invalid-date'),
    invalidDateTime: claudeTemplate('elicit-invalid-date-time'),
    invalidPattern: claudeTemplate('elicit-invalid-pattern'),
    kindInteger: claudeTemplate('elicit-kind-integer'),
    kindNumber: claudeTemplate('elicit-kind-number'),
    hintRange: claudeTemplate('elicit-hint-range'),
    hintMin: claudeTemplate('elicit-hint-min'),
    hintMax: claudeTemplate('elicit-hint-max'),
    hintJson: claudeTemplate('elicit-hint-json'),
    hintFormat: claudeTemplate('elicit-hint-format'),
    urlAccept: claudeTemplate('elicit-url-accept'),
    urlAcceptDesc: claudeTemplate('elicit-url-accept-desc'),
    urlQuestion: claudeTemplate('elicit-url-question'),
    urlDetail: claudeTemplate('elicit-url-detail'),
    urlNotice: claudeTemplate('elicit-url-notice'),
    urlComplete: claudeTemplate('elicit-url-complete'),
    urlMissing: claudeTemplate('elicit-url-missing'),
    unsupported: claudeTemplate('elicit-unsupported'),
  }
}
