/** ACP-owned text; the host supplies the live language without an i18n import. */
import type { BackendLocale } from '../../agent/backend.js'
import { fillTemplate, type TextParams } from '../shared/localized-text.js'

export const acpTexts = {
  'auth-unknown': { zh: '登录状态未知；agent 没有提供账户信息。', ja: 'ログイン状態は不明です。エージェントがアカウント情報を提供していません。', en: 'Authentication status is unknown; the agent has not reported an account.' },
  'auth-required': { zh: '需要登录。请使用 /login，之后自行重新提交消息。', ja: 'ログインが必要です。/login を使用し、その後メッセージを再送信してください。', en: 'Authentication is required. Use /login, then submit your message again.' },
  'auth-completed': { zh: 'agent 已完成认证请求；账户信息仍未知。', ja: 'エージェントは認証リクエストを完了しましたが、アカウント情報はまだ不明です。', en: 'The agent completed the authentication request; account details remain unknown.' },
  'auth-choose': { zh: '选择 agent 声明的登录方式', ja: 'エージェントが提示したログイン方法を選択してください', en: 'Choose an authentication method advertised by the agent' },
  'auth-external': { zh: '请在外部终端使用 agent 的 CLI 登录（{{methods}}），然后重新打开会话。', ja: 'このセッション外でエージェントの CLI（{{methods}}）を使用してログインし、セッションを開き直してください。', en: 'Sign in outside this session using the agent CLI ({{methods}}), then reopen the session.' },
  'auth-open-required': { zh: 'agent 要求先登录。请在外部终端使用 agent 的 CLI 登录，然后重新打开会话。', ja: 'エージェントがログインを要求しています。このセッション外でエージェントの CLI を使用してログインし、セッションを開き直してください。', en: 'The agent requires authentication. Sign in outside this session using its CLI, then open it again.' },
  'auth-closed': { zh: 'ACP 会话已关闭。', ja: 'ACP セッションが閉じられています。', en: 'The ACP session is closed.' },
  'auth-busy': { zh: '会话正在执行回合；请先完成或取消回合再登录。', ja: 'セッションはターンを実行中です。完了またはキャンセルしてからログインしてください。', en: 'The session is busy with a turn; finish or cancel it before signing in.' },
  'auth-cancelled': { zh: '已取消登录；没有发送认证请求。', ja: 'ログインをキャンセルしました。認証リクエストは送信されていません。', en: 'Authentication was cancelled; no request was sent.' },
  'auth-failed': { zh: '认证请求失败：{{error}}', ja: '認証リクエストに失敗しました：{{error}}', en: 'The authentication request failed: {{error}}' },
  'auth-reopen': { zh: '请重新打开或恢复此会话以重新连接；不会自动重连或重发消息。', ja: 'このセッションを開き直すか復元して再接続してください。自動再接続やメッセージの再送信は行いません。', en: 'Reopen or resume this session to connect again; no automatic reconnect or message retry was attempted.' },
  'auth-unavailable': { zh: 'agent 没有声明可用的此登录方式。', ja: 'この対応済みログイン方法は、エージェントから提示されていません。', en: 'The agent did not advertise this supported authentication method.' },
  'auth-stopped': { zh: '已停止等待认证；未确认登录成功。', ja: '認証待ちを停止しました。ログイン成功は確認されていません。', en: 'Stopped waiting for authentication; completion was not confirmed.' },
  'auth-logged-out': { zh: 'agent 已完成退出请求。现有会话是否失效由 agent 决定；不会自动重新登录或重发消息。', ja: 'エージェントはログアウト要求を完了しました。既存セッションが無効かどうかはエージェント次第です。自動ログインやメッセージの再送信は行いません。', en: 'The agent completed the logout request. Existing session validity is agent-owned; no automatic login or message retry was attempted.' },
  'agy-key-missing': { zh: '进程环境中没有 GEMINI_API_KEY。请在主机选择 API Key 后重试。', ja: '起動環境に GEMINI_API_KEY がありません。ホストで API key を選択して再試行してください。', en: 'GEMINI_API_KEY is missing from the launch environment. Select an API key in the host and retry.' },
  'agy-auth-wait': { zh: '等待 agent 完成认证，可取消等待。', ja: 'エージェントの認証完了を待機中です。待機はキャンセルできます。', en: 'Waiting for the agent to authenticate; you can cancel.' },
  'agy-google-wait': { zh: '等待 Google 认证。如未在主机打开浏览器，本客户端目前没有已确认的登录链接传递方式，可取消后重试。', ja: 'Google 認証を待機中です。ホストでブラウザが開かない場合、このクライアントには確認済みのログインリンク受け渡し手段がまだありません。キャンセルして再試行できます。', en: 'Waiting for Google authentication. If no browser opens on the host, this client has no confirmed login-link transport yet; you can cancel and retry.' },
  'agy-auth-cancel': { zh: '取消等待', ja: '認証をキャンセル', en: 'Cancel authentication' },
  'agy-auth-failed': { zh: 'agent 未完成认证或恢复原会话，请检查主机登录设置后重试。', ja: 'エージェントが認証を完了せず、元のセッションも復元できませんでした。ホストのログイン設定を確認して再試行してください。', en: 'The agent did not finish authentication or restore the existing session. Check the host login settings and retry.' },
  'agy-logout-unavailable': { zh: '当前 agent 进程没有声明退出登录能力。', ja: '現在のエージェントプロセスはログアウト機能に対応していません。', en: 'The current agent process did not advertise logout support.' },
  'agy-logout-failed': { zh: '未能完成 agent 退出请求，请检查登录设置。', ja: 'エージェントのログアウト要求を完了できませんでした。ログイン設定を確認してください。', en: 'The agent logout request did not finish; check the login settings.' },
  'agy-close-failed': { zh: '认证完成，但旧 agent 进程未确认关闭。', ja: '認証は完了しましたが、以前のエージェントプロセスの終了を確認できませんでした。', en: 'Authentication completed, but the previous agent process did not confirm shutdown.' },
  'agy-mode-bypass': { zh: '跳过权限', ja: '権限をバイパス', en: 'Bypass permissions' },
  'agy-mode-bypass-desc': { zh: '所有权限请求都直接允许，不再询问（谨慎使用）', ja: 'すべての権限リクエストを確認なしで許可します（慎重に使用）', en: 'Allows every permission request without asking (use with care)' },
  'acp-mode-default': { zh: '默认', ja: 'デフォルト', en: 'Default' },
  'acp-mode-default-desc': { zh: '执行敏感操作前询问权限', ja: '影響の大きい操作の前に承認を求めます', en: 'Ask for approval before sensitive actions' },
  'agy-settings-restore-failed': { zh: '没能恢复之前选的会话设置：{{error}}', ja: '以前に選択したセッション設定を復元できませんでした：{{error}}', en: 'Could not restore the session settings picked earlier: {{error}}' },
  'agy-open-required': { zh: 'Antigravity 要求先登录。请在主机的 Agent 登录设置中认证，再重新打开会话。', ja: 'Antigravity はログインを要求しています。ホストのエージェントログイン設定で認証し、セッションを開き直してください。', en: 'Antigravity requires authentication. Sign in through the host Agent login settings, then open the session again.' },
  'auth-terminal-failed': { zh: '终端登录命令未成功退出（{{detail}}）；原有连接保持不变。', ja: 'ターミナルログインコマンドが正常に終了しませんでした（{{detail}}）。既存の接続は維持されています。', en: 'The terminal login command exited unsuccessfully ({{detail}}); the existing connection was kept.' },
  'auth-terminal-new-session': { zh: '终端登录成功；当前 agent 不支持恢复原会话，已开启新会话。', ja: 'ターミナルログインに成功しました。エージェントが元のセッションの復元に対応していないため、新しいセッションを開きました。', en: 'Terminal sign-in succeeded; the agent does not support resuming the previous session, so a new session was opened.' },
  'auth-terminal-fallback-name': { zh: 'CLI 终端登录（{{command}}）', ja: 'CLI ターミナルログイン（{{command}}）', en: 'CLI terminal sign-in ({{command}})' },
  'doctor-unknown': { zh: '未知', ja: '不明', en: 'unknown' },
  'doctor-agent': { zh: 'ACP 进程：{{command}}（版本 {{version}}）', ja: 'ACP エージェント：{{command}}（バージョン {{version}}）', en: 'ACP agent: {{command}} (version {{version}})' },
  'doctor-status': { zh: 'ACP 状态：{{status}} · 模式：{{mode}}', ja: 'ACP 状態：{{status}} · モード：{{mode}}', en: 'ACP status: {{status}} · mode: {{mode}}' },
  'doctor-stderr-header': { zh: '最近 ACP stderr（{{count}} 行）：', ja: '直近の ACP stderr（{{count}} 行）：', en: 'Recent ACP stderr ({{count}} lines):' },
  'pi-missing-with-npx': { zh: '未在 PATH 找到 pi-acp（检测到 npx：可用 `npx -y pi-acp` 试运行，或执行 `npm i -g @earendil-works/pi-coding-agent pi-acp` 安装，然后运行 `pi` 登录）。', ja: 'PATH 上に pi-acp が見つかりません（npx は利用可能です：`npx -y pi-acp` で試すか、`npm i -g @earendil-works/pi-coding-agent pi-acp` でインストールし、その後 `pi` を実行してログインしてください）。', en: 'pi-acp not found on PATH (npx is available: run `npx -y pi-acp` to try it, or install with `npm i -g @earendil-works/pi-coding-agent pi-acp`, then run `pi` to sign in).' },
} as const

export function acpText(locale: BackendLocale, key: keyof typeof acpTexts, params: TextParams = {}): string {
  return fillTemplate(acpTexts[key][locale], params)
}
