/**
 * Japanese copy pools for the working-activity status line.
 *
 * The upstream package ships zh/en pools; this companion provides the ja
 * pools consumed when the active UI language is Japanese.
 */

export const JA_THINKING_PHRASES = [
    'うーん、整理中', 'ちょっと考えます', '頭をフル回転中', '思考中', '少し待って',
    '考えをまとめています', '確認中', '論理を組み立て中', 'あと少し', '考えを巡らせ中',
    '読み解いています', '考え中です', 'ロジックを確認中', 'ちょっと待ってね', '思考を進めています',
    '方針を検討中', 'じっくり考えます', '考えています', '少し考えさせて', '思考モード',
    '調査中', '検討中', '整理しています', '頭の中でシミュレーション中', '落ち着いて考えます',
    '答えを準備中', 'もう少し', '分析中', '構想中', '考えを深めています',
];

export const JA_THINKING_TIERS = [
    {
        atMs: 30_000,
        pool: ['30秒経過、まだ考え中', 'もう少しでまとまります', '急がず確認中', '思考を続けています', 'あと少しで結果が出ます', 'もう少し待ってね', '検討を深めています', 'もうすぐです'],
    },
    {
        atMs: 60_000,
        pool: ['1分経過、まだ検討中', '少し複雑な問題です', 'もう少し調べます', '慎重に確認中', '1分経過、続行中', '急がず進めています', 'まだ分析中です', 'もうすぐ結論が出ます'],
    },
    {
        atMs: 300_000,
        pool: ['5分経過、大きな作業です', 'じっくり取り組んでいます', 'まだ調査中です', '難しめの問題です', 'もう少しで終わります', '着実に進めています', 'もう少しだけ待ってね', '大物を片付けています'],
    },
];

export const JA_WAITING_PHRASES = [
    'モデルを呼び出し中…', 'モデルの応答待ち', 'もうすぐ返ってきます', '少し待ってね', 'モデル起動中',
    '応答を準備中', 'モデルが考えています', 'もうすぐ返答が届きます', '待機中', 'モデルの応答を待っています',
    'まもなく開始', 'モデルの準備待ち', 'モデルに問い合わせ中', 'ちょっと待って', 'もうすぐ応答が来ます',
    'モデル：今いきます', '応答待ちです', 'もう少しで届きます', '順番待ちです', 'モデルが準備中',
];

export const JA_ACTION_MAP = [
    { test: /^(read|read_file|cat)$/i, actions: ['ファイルを読む', '読み込んで確認', 'ファイルを確認', '目を通し中'] },
    { test: /^(write|write_file|create_file)$/i, actions: ['書き込み中', 'ファイルを作成', '記録中', '書いています'] },
    { test: /^(edit|edit_file|str_replace|apply_patch|search_replace)$/i, actions: ['編集中', '修正中', '調整中', '手直し中'] },
    { test: /^(bash|shell|run|exec|powershell|pwsh|cmd)$/i, actions: ['コマンド実行中', 'シェルを実行', '実行中', 'ターミナル操作中'] },
    { test: /^(grep|rg|search|search_in_files|ffgrep)$/i, actions: ['検索中', '一致箇所を検索', 'キーワード検索', '探しています'] },
    { test: /^(find|glob|fffind)$/i, actions: ['ファイルを探索', '場所を確認', '候補を検索', '探しています'] },
    { test: /^(ls|list_dir|list)$/i, actions: ['一覧を確認', 'ディレクトリを表示', '中身を確認', '一覧を取得中'] },
    { test: /^(web_search|search_web|brave|tavily|exa|search-layer)$/i, actions: ['Web 検索中', '情報を検索', 'ネットを確認', '検索しています'] },
    { test: /^(web_fetch|fetch|fetch_content|get_search_content|batch_web_fetch)$/i, actions: ['ページを取得', '内容を取得中', 'Web を確認', '読み込み中'] },
    { test: /^(mcp)/i, actions: ['MCP を呼び出し', 'ツールを呼び出し', '外部サービスを確認', 'MCP を実行中'] },
    { test: /^(recall)$/i, actions: ['記憶を検索', '思い出し中', '記録を確認', '過去の記録を確認'] },
    { test: /^(subagent|agent|task)$/i, actions: ['サブエージェントを起動', 'タスクを委譲', '並行作業中', '作業を依頼中'] },
    { test: /^(todo|manage_todo_list)$/i, actions: ['タスクを整理', 'リストを更新', 'TODO を確認', '進捗を記録'] },
    { test: /^(browser|chrome|playwright|agent_browser|chrome_devtools)/i, actions: ['ブラウザを操作', 'ページを確認', '画面を操作中', 'ブラウザ作業中'] },
    { test: /^(git|gh|github)/i, actions: ['Git を操作', 'Git コマンド実行中', '履歴を確認', 'リポジトリ操作中'] },
    { test: /^(notebook|jupyter)/i, actions: ['ノートを記録', 'セルを実行', 'ノートブック操作', '記録中'] },
    { test: /^(ctx_execute|ctx_execute_file|ctx_batch_execute)$/i, actions: ['スニペットを実行', 'コードを実行', '計算中', 'バッチ実行中'] },
    { test: /^(ctx_search|ctx_index|ctx_fetch_and_index)$/i, actions: ['コンテキストを検索', '索引を確認', '記録を検索', '検索中'] },
    { test: /^(ctx_stats|ctx_doctor|ctx_upgrade|ctx_purge|ctx_insight)$/i, actions: ['状態を確認', '統計を取得', '診断中', '確認中'] },
    { test: /^(ask_user_question|ask)$/i, actions: ['確認中', '質問中', '判断を確認', '確認しています'] },
    { test: /^(goal_complete|goal_blocked)$/i, actions: ['ゴールを更新', '目標を確認', '進捗を記録', '状態を更新'] },
    { test: /^(todo_write)$/i, actions: ['タスクを記録', 'リストを更新', '進捗を保存'] },
];

export const JA_FALLBACK_ACTIONS = ['作業中', '呼び出し中', '実行中', '処理中', '確認中'];
export const JA_FAIL_PHRASES = ['失敗しました', 'うまくいきませんでした', 'エラーになりました', 'やり直しが必要です', '途中で止まりました'];
export const JA_DONE_PHRASES = ['完了しました', '終わりました', 'できました', 'すんなり完了', 'お待たせしました'];
export const JA_NIGHT_PHRASES = ['深夜作業中', '夜も進めています', '静かに作業中', '夜間モード', '遅くまでお疲れさま'];
export const JA_RARE_PHRASES = ['SSR！レア枠が出ました', '隠しフレーズを発見！', '当たり！激レア演出です', '伝説のドロップ！', 'レア度 MAX！お見事'];
export const JA_WEEKEND_PHRASES = ['週末も作業中', '休日作業中', '週末モード', '休日もコツコツ進行中', '週末お疲れさま'];
export const JA_LUNAR_NEW_YEAR_PHRASES = ['明けましておめでとうございます', 'お正月も作業中', '今年もよろしくお願いします', '新春作業中'];
export const JA_CONTINUE_PHRASES = ['続けます', '再開しました', '続きを進めます', 'もう一度いきます', 'さあ、続きから'];
export const JA_COMPACT_PHRASES = ['履歴を整理しました', 'コンテキストを圧縮しました', 'すっきりまとめました', '空きスペースができました', '少し軽くなりました'];
export const JA_OVERFLOW_PHRASES = ['容量いっぱいです！', 'もう入りきりません！', '上限を超えました！', '長すぎます、あふれそう！'];
export const JA_COMPACT_RETRY_PHRASES = ['もう一度やり直します', '気を取り直して再開します', 'さあ、続きを再実行します'];
export const JA_TOOL_OPENING_PHRASES = ['では始めます', '作業に入ります', '実行します', '取りかかります'];

export const JA_HOLIDAY_PHRASES = {
    '01-01': ['あけましておめでとうございます', '元日も作業中', '新年の作業開始'],
    '02-14': ['バレンタインデーですね', '今日は特別な日', '甘いもの休憩でも'],
    '04-01': ['エイプリルフールです', '今日は冗談の日', '今日は偽エラーに注意'],
    '05-01': ['メーデーですね', '連休も作業中', '今日は休日です'],
    '06-01': ['今日から6月', '月初めも作業中', '6月もよろしく'],
    '10-31': ['ハロウィンですね', 'お菓子より作業中', '仮装気分で作業中'],
    '12-24': ['クリスマスイブですね', 'プレゼントより作業中', '今夜は特別な夜'],
    '12-25': ['メリークリスマス', 'クリスマスも作業中', '素敵な一日を'],
    '12-31': ['大晦日ですね', '年越し準備中', '今年もお疲れさまでした'],
};

export const JA_MODEL_QUIPS = {
    claude: ['Claude に切り替えました', 'Claude が担当します', 'Claude 実行中'],
    gpt: ['GPT に切り替えました', 'GPT が担当します', 'GPT 実行中'],
    grok: ['Grok に切り替えました', 'Grok が担当します', 'Grok 実行中'],
    gemini: ['Gemini に切り替えました', 'Gemini が担当します', 'Gemini 実行中'],
    deepseek: ['DeepSeek に切り替えました', 'DeepSeek が担当します', 'DeepSeek 実行中'],
    haiku: ['Haiku で軽快に', 'Haiku が担当します', 'Haiku 実行中'],
    sonnet: ['Sonnet に切り替えました', 'Sonnet が担当します', 'Sonnet 実行中'],
    opus: ['Opus に切り替えました', 'Opus が担当します', 'Opus 実行中'],
    flash: ['Flash で高速に', 'Flash が担当します', 'Flash 実行中'],
    pro: ['Pro でじっくり', 'Pro が担当します', 'Pro 実行中'],
    mini: ['Mini で軽く', 'Mini が担当します', 'Mini 実行中'],
};
