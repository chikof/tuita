app_name = tuita
loading = 読み込み中
close = 閉じる
dismiss = 閉じる
notifications = 通知
avatar_more = ほか{ $count }人
char_counter_left =
    { $count ->
       *[other] 残り{ $count }文字
    }
char_counter_over =
    { $count ->
       *[other] { $count }文字オーバー
    }
not_found_title = ここには何もありません
not_found_body = このページは存在しないか、移動されました。
not_found_back = 戻る
tagline = すべてのポストを、2色のインクで。
error_title = 問題が発生しました
cancel = キャンセル
retry = もう一度試す
back = 戻る
view = 見る
follow = フォロー
following = フォロー中
follows_you = フォローされています
verified = 認証済みアカウント
bot_account = 自動化アカウント
bot_label = ボット
link_copied = リンクをクリップボードにコピーしました
text_copied = テキストをコピーしました
time_now = たった今
time_minutes = { $n }分
time_hours = { $n }時間
time_days = { $n }日
nav_main = メイン
nav_home = ホーム
nav_explore = 話題を検索
nav_notifications = 通知
nav_bookmarks = ブックマーク
nav_profile = プロフィール
nav_settings = 設定
nav_compose = ポストする
nav_menu = メニュー
badge_unread = 未読{ $count }件
account_menu = アカウント
account_switch = アカウントを切り替え
account_switch_to = { $handle }に切り替え
account_add = アカウントを追加
account_logout = { $handle }をログアウト
account_logout_all = すべてのアカウントからログアウト
home_feed = タイムライン
home_for_you = おすすめ
home_following = フォロー中
home_empty_title = まだ何もありません
home_empty_body = 最初のポストをしてみましょう。
home_following_empty_title = あなたの周りは静かです
home_following_empty_body = ユーザーをフォローすると、そのポストやリポストがこのタイムラインに表示されます。
home_find_people = ユーザーを探す
new_posts =
    { $count ->
       *[other] 新しいポスト{ $count }件を表示
    }
new_posts_many = 新しいポスト99件以上を表示
composer_title = 新しいポスト
composer_reply_title = 返信
composer_quote_title = ポストを引用
composer_placeholder = いまどうしてる？
composer_reply_placeholder = 返信をポスト
composer_text_label = ポストの本文
composer_replying_to = { $handle }に返信
composer_cw_label = コンテンツ警告
composer_cw_placeholder = コンテンツ警告（例：ネタバレ）
composer_cw_toggle = コンテンツ警告を追加
composer_sensitive_toggle = メディアをセンシティブに設定
composer_options = ポストのオプション
composer_policy_label = 返信できる人
composer_suggestions = 候補
composer_tag_posts =
    { $count ->
       *[other] { $compact }件のポスト
    }
composer_post = ポストする
composer_reply = 返信
policy_everyone = 誰でも返信できます
policy_following = フォローしている人が返信できます
policy_mentioned = メンションした人だけが返信できます
post_sent = ポストしました
post_by = { $name }さんのポスト
post_reposted_by = { $name }さんがリポスト
post_pinned = 固定されたポスト
post_replying_to = { $handle }に返信
post_replying_unavailable = 表示できないポストへの返信
post_unavailable = このポストは表示できません。
post_menu = もっと見る
post_copy_link = リンクをコピー
post_copy_text = テキストをコピー
post_pin = プロフィールに固定
post_unpin = 固定を解除
post_pinned_toast = プロフィールに固定しました
post_unpinned = 固定を解除しました
post_delete = ポストを削除
post_delete_title = ポストを削除しますか？
post_delete_body = この操作は取り消せません。プロフィール、フォロワーのタイムライン、検索から削除されます。
post_deleted = ポストを削除しました
post_view_profile = { $handle }を表示
post_mute = { $handle }をミュート
post_block = { $handle }をブロック
post_reply_label = 返信（{ $count }）
post_reply_following_only = 投稿者がフォローしている人だけが返信できます。
post_reply_mentioned_only = このポストでメンションされた人だけが返信できます。
post_repost_menu = リポストのオプション
post_repost = リポスト
post_undo_repost = リポストを取り消す
post_quote = 引用
post_reposts_label = リポストと引用（{ $count }）
post_like_label = いいね（{ $count }）
post_bookmark_label = ブックマーク
post_share = 共有またはリンクをコピー
cw_show = 表示
cw_hide = 非表示
cw_label = コンテンツ警告：{ $reason }
muted_toast = { $handle }をミュートしました
unmuted_toast = { $handle }のミュートを解除しました
blocked_toast = { $handle }をブロックしました
unblocked_toast = { $handle }のブロックを解除しました
block_title = { $handle }をブロックしますか？
block_body = 相手はあなたをフォローできなくなり、あなたにも相手のポストは表示されません。相手には通知されません。
block_confirm = ブロック
notify_like = @{ $handle }さんがあなたのポストにいいねしました
notify_repost = @{ $handle }さんがあなたのポストをリポストしました
notify_reply = @{ $handle }さんがあなたに返信しました
notify_mention = @{ $handle }さんがあなたをメンションしました
notify_quote = @{ $handle }さんがあなたのポストを引用しました
notify_follow = @{ $handle }さんがあなたをフォローしました
notify_follow_request = @{ $handle }さんがフォローをリクエストしました
notify_poll = 参加した投票が終了しました
notify_affiliation = @{ $handle }さんがあなたを所属に招待しました
shortcuts_title = キーボードショートカット
shortcut_group_navigation = 移動
shortcut_group_actions = 操作
shortcut_or = /
shortcut_then = 次に
shortcut_plus = +
shortcut_next_prev = 次／前のポスト
shortcut_open = ポストを開く
shortcut_search = 検索
shortcut_go_home = ホーム
shortcut_go_explore = 話題を検索
shortcut_go_notifications = 通知
shortcut_go_bookmarks = ブックマーク
shortcut_go_profile = 自分のプロフィール
shortcut_go_settings = 設定
shortcut_new_post = 新しいポスト
shortcut_like = いいね
shortcut_reply = 返信
shortcut_repost = リポストまたは引用
shortcut_bookmark = ブックマーク
shortcut_send = ポストを送信
shortcut_help = このヘルプを表示
auth_login_title = ログイン
auth_add_title = 別のアカウントを追加
auth_add_sub = ログインすると、この端末でログアウトせずに最大{ $max }個のアカウントを切り替えられます。
auth_signup_title = アカウントを作成
auth_handle = ユーザー名
auth_password = パスワード
auth_display_name = 表示名
auth_handle_hint = 3〜15文字の英数字またはアンダースコア
auth_password_hint = 8文字以上
auth_consent_pre = { $minAge }歳以上であることを確認し、
auth_consent_terms = 利用規約
auth_consent_and = と
auth_consent_privacy = プライバシーポリシー
auth_consent_end = に同意します。
auth_consent_required = 利用規約とプライバシーポリシーに同意してください。
auth_signin = ログイン
auth_signin_add = ログインして切り替え
auth_create = アカウントを作成
auth_to_signup = はじめての方は、アカウントを作成
auth_to_login = アカウントをお持ちの方は、ログイン
auth_closed = このインスタンスでは現在、新規登録を受け付けていません。
landing_nav = フッター
landing_rules = ルール
landing_stats = 現在の状況
landing_people = ユーザー
landing_posts = ポスト
landing_clock = 現地時刻
landing_trends = トレンド
landing_trend =
    { $count ->
       *[other] { $count }件のポスト
    }
landing_join = { $name }に参加
landing_join_sub = アカウントを作って、2色のインクでポストしましょう。
landing_closed = 現在、新規登録を受け付けていません。アカウントをお持ちの方は、ログインしてください。
landing_terms = 規約
landing_privacy = プライバシー
landing_source = ソースコード
landing_powered = tuita { $version }で動作中
docs_terms_title = 利用規約
docs_privacy_title = プライバシーポリシー
docs_updated = 最終更新：{ $date }
docs_date = 2026年11月5日
docs_see_privacy = プライバシーポリシーもご覧ください。
docs_see_terms = 利用規約もご覧ください。
docs_contact_fallback = インスタンスの管理者（ダイレクトメッセージまたは通報経由）
docs_terms_agreement_h = 1. 同意
docs_terms_agreement_p = この利用規約（以下「本規約」）は、{ $domain }のtuitaインスタンス{ $name }（以下「本サービス」、「当方」）の利用に適用されます。アカウントを作成するか本サービスを利用することで、本規約とプライバシーポリシーに同意したものとみなされます。同意しない場合は、本サービスを利用しないでください。
docs_terms_eligibility_h = 2. 利用できる人
docs_terms_eligibility_p = { $minAge }歳以上、またはお住まいの地域でデジタル同意が可能な最低年齢のいずれか高い方の年齢以上である必要があります。また、拘束力のある契約を結べること、適用される法律により本サービスの利用を禁じられていないことが必要です。
docs_terms_account_h = 3. アカウント
docs_terms_account_1 = パスワードは秘密にしてください。アカウントでの行為は、ご自身の責任となります。
docs_terms_account_2 = ユーザー名で他の個人や組織になりすましたり、自分が誰であるかを誤解させたりしてはいけません。
docs_terms_account_3 = アカウントが不正に使われたと思われる場合は、すぐにお知らせください。設定 → アカウントから他のセッションをログアウトできます。
docs_terms_content_h = 4. コンテンツ
docs_terms_content_p1 = 投稿したコンテンツの所有権は、あなたが保持します。あなたは当方に対し、本サービスの運営と改善のためだけに、コンテンツを保存、表示、複製、配信するための、世界中で有効な非独占的かつ無償のライセンスを付与します。これには、連合するtuitaインスタンスへの送信も含まれます（第6条を参照）。このライセンスは、コンテンツまたはアカウントを削除した時点で終了します。ただし、すでに他のインスタンスに配信されたコピーや、他のユーザーが保存したコピーは除きます。
docs_terms_content_p2 = 投稿内容の責任は、あなたにあります。共有する権利のあるコンテンツだけを投稿してください。
docs_terms_rules_h = 5. コミュニティルール
docs_terms_rules_lead = { $name }を利用するにあたり、法律または次のルールに違反しないことに同意します：
docs_terms_rules_p = また、セキュリティ対策の回避、大規模なスクレイピング、マルウェアの送信、過負荷をかける行為など、本サービスを攻撃しないことにも同意します。
docs_terms_federation_h = 6. 連合
docs_terms_federation_p = { $name }は、管理者が承認した他の独立したtuitaインスタンスと接続（「連合」）できます。別のインスタンスのユーザーとやり取りすると、あなたの公開プロフィール、公開ポスト、およびそのやり取り（フォロー、いいね、リポスト、返信、ダイレクトメッセージなど）がそのインスタンスに送信されます。他のインスタンスは、他の人がそれぞれの規約のもとで運営しています。コンテンツが他のインスタンスに渡ると、当方で管理や削除をすることはできません。ただし、あなたが何かを削除したときは、削除リクエストを送信します。
docs_terms_moderation_h = 7. モデレーションと措置
docs_terms_moderation_p = モデレーターは、本規約または法律に違反するコンテンツの削除、機能の制限、アカウントの凍結を行うことがあります。可能な場合は、理由をお知らせします。誰でもポストやアカウントを通報できます。通報はこのインスタンスのモデレーターに届きます。当方は、いつでも任意のインスタンスとの連合を停止することがあります。
docs_terms_termination_h = 8. 退会
docs_terms_termination_p = 設定 → アカウントから、いつでもデータをエクスポートしたり、アカウントを削除したりできます。本規約に重大または繰り返し違反した場合、利用を停止または終了することがあります。また、本サービスを終了する場合があり、その際は可能な限り事前に合理的な通知を行います。
docs_terms_disclaimers_h = 9. 免責と責任
docs_terms_disclaimers_p = 本サービスは、法律で認められる最大限の範囲で、いかなる種類の保証もなく「現状有姿」かつ「提供可能な状態」で提供されます。当方は、間接的、付随的、結果的な損害、またはユーザーや他のインスタンスが投稿したコンテンツについて責任を負いません。本規約は、法律上制限できない責任や、消費者としての法定の権利を制限するものではありません。
docs_terms_changes_h = 10. 変更
docs_terms_changes_p = 本規約は更新されることがあります。重要な変更がある場合は、施行前にアプリ内でお知らせします。変更後も本サービスを使い続けた場合、新しい規約に同意したものとみなされます。
docs_terms_contact_h = 11. お問い合わせ
docs_terms_contact_lead = 本規約に関するご質問：
docs_privacy_summary_h = 要点
docs_privacy_summary_1 = 広告も、追跡スクリプトも、データの販売もありません。
docs_privacy_summary_2 = Cookieはログイン状態を保つための1つだけです。テーマ設定はブラウザに保存されます。
docs_privacy_summary_3 = 公開ポストは公開され、連合するtuitaインスタンスにも届くことがあります。
docs_privacy_summary_4 = 同じサーバー上のアカウント間のダイレクトメッセージは、双方が暗号化をオンにするとエンドツーエンドで暗号化されます。サーバーが読めないテキストとして保存されるため、データベースが流出しても、保存データを見られても、内容は分かりません。他のサーバーのユーザー宛てのメッセージや、暗号化をオンにする前に送ったメッセージはこの方式では暗号化されず、管理者は技術的に読むことができます。また、このサーバーは暗号化を行うアプリも配信しているため、管理者がそのアプリを改変すれば、入力内容を取得できてしまいます。
docs_privacy_summary_5 = データはいつでもエクスポートまたは削除できます。
docs_privacy_controller_h = 1. 運営者
docs_privacy_controller_p = このポリシーは、{ $domain }の{ $name }に適用されます。運営はインスタンスの管理者が行い、データの取り扱い方法も管理者が決定します。
docs_privacy_collect_h = 2. 収集する情報
docs_privacy_collect_1 = アカウント情報：ユーザー名、表示名、パスワード（ソルト付きargon2idハッシュとしてのみ保存）、プロフィールの詳細（自己紹介、場所、ウェブサイト、アイコン、バナー、形、色）。
docs_privacy_collect_2 = コンテンツ：ポスト、画像、返信、いいね、リポスト、ブックマーク、フォロー、ブロック、ミュート、通報。
docs_privacy_collect_3 = ダイレクトメッセージ：あなたと相手に配信できるよう、このサーバーに保存されます。エンドツーエンドで暗号化されたメッセージは、当方が読めない暗号文として保存されます。誰が誰にいつ送ったかは当方から見えます。それ以外のメッセージは平文で保存されます。暗号鍵は、当方が知ることのないパスフレーズでロックされた形でのみここに保存されます。
docs_privacy_collect_4 = セッション情報：ログイン中の端末ごとのブラウザのユーザーエージェント、IPアドレス、最終利用時刻。セッションの確認とログアウトのために使います。
docs_privacy_collect_5 = 短期間のセキュリティ情報：レート制限のため、IPアドレスを数分間だけメモリに保持します。
docs_privacy_collect_p = プロフィールに入力しない限り、メールアドレス、電話番号、連絡先、位置情報は収集しません。
docs_privacy_use_h = 3. 利用目的
docs_privacy_use_p = 本サービスの運営のためだけに使います。プロフィールとポストの表示、タイムラインと通知の作成、メッセージの配信、アカウントの保護、不正の防止、規約の執行です。「おすすめ」タイムラインは、いいね、リポスト、返信、経過時間でポストを並べます。あなたのプロファイリングはしません。
docs_privacy_visibility_h = 4. 他のユーザーに見える情報
docs_privacy_visibility_p = プロフィール、ポスト、返信、リポスト、いいね、フォロワー、フォロー中は、このインスタンスにログインしている全員と連合インスタンスに公開されます。誰かがポストやプロフィールへのリンクを共有すると、Discord、Slack、iMessageなどのアプリが、公開ポスト、その画像、公開プロフィールの詳細を含むプレビューを取得することがあります。コンテンツ警告付きまたはセンシティブ設定のポストは、本文と画像なしでプレビューされます。ブックマーク、ブロック、ミュート、通報、設定は非公開です。「おすすめに表示する」をオフにしても、正確なユーザー名で検索すれば見つけられます。
docs_privacy_federation_h = 5. 連合
docs_privacy_federation_p = 別のtuitaインスタンスのユーザーをフォロー、返信、メンション、いいね、リポストしたり、メッセージを送ったりすると、必要なデータをそのインスタンスに送信します。送信されるのは、公開プロフィール、ポストややり取りの内容、ダイレクトメッセージの場合はメッセージ本文です。他のインスタンスへのダイレクトメッセージはエンドツーエンドで暗号化されません。フォロワーのインスタンスには、あなたの公開ポストとプロフィールの更新が届きます。これらのインスタンスは独立して運営され、それぞれのポリシーに従ってデータを保存します。ポストやアカウントを削除すると、連合インスタンスにコピーの削除を依頼しますが、削除を保証することはできません。
docs_privacy_cookies_h = 6. Cookieとローカルストレージ
docs_privacy_cookies_p = 厳密に必要なHttpOnlyのセッションCookieを1つだけ使用します。テーマ、色、文字サイズ、動きの設定は、ブラウザのローカルストレージに保存され、当方には送信されません。
docs_privacy_retention_h = 7. データの保存期間
docs_privacy_retention_1 = コンテンツとアカウント情報は、あなたが削除するまで保存されます。
docs_privacy_retention_2 = 削除したポストはすぐに公開から外れ、本文と画像は消去されます。
docs_privacy_retention_3 = アカウントを削除すると、ポスト、いいね、フォロー、メッセージ、セッションを削除し、アカウントの記録を匿名化します。
docs_privacy_retention_4 = セッションは30日で期限切れになります。ログアウトするとすぐに無効になります。
docs_privacy_retention_5 = モデレーションの通報と管理者の監査ログは、本サービスの安全を保つために必要な期間保管されます。
docs_privacy_rights_h = 8. あなたの権利
docs_privacy_rights_p = お住まいの地域（GDPRやCCPAなど）によっては、データへのアクセス、訂正、エクスポート、削除を求める権利や、処理に異議を唱えたり制限したりする権利があります。ほとんどの操作は、設定 → アカウントで自分で行えます。プロフィールの編集、データのダウンロード、アカウントの削除です。それ以外は、こちらまでご連絡ください：
docs_privacy_rights_end = お住まいの地域のデータ保護当局に苦情を申し立てることもできます。
docs_privacy_security_h = 9. セキュリティ
docs_privacy_security_p = パスワードはscryptでハッシュ化されます。セッショントークンはハッシュとしてのみ保存されます。連合インスタンス間のリクエストはEd25519鍵で署名されます。完全に安全なシステムはないため、固有のパスワードを使ってください。
docs_privacy_children_h = 10. 子ども
docs_privacy_children_p = 本サービスは、規約で定める最低年齢未満の子どもを対象としていません。子どもがアカウントを持っていると思われる場合は、通報してください。
docs_privacy_changes_h = 11. 変更
docs_privacy_changes_p = このポリシーの変更はここに掲載し、上の日付を更新します。重要な変更はアプリ内でお知らせします。
docs_privacy_contact_h = 12. お問い合わせ
docs_privacy_contact_lead = プライバシーに関するご質問やご請求：
profile_posts =
    { $count ->
       *[other] { $compact }件のポスト
    }
profile_edit = プロフィールを編集
profile_more = もっと見る
profile_copy_link = プロフィールのリンクをコピー
profile_mute = { $handle }をミュート
profile_unmute = { $handle }のミュートを解除
profile_block = { $handle }をブロック
profile_unblock = { $handle }のブロックを解除
profile_unblock_button = ブロック解除
profile_suspended = このアカウントは凍結されています。運営チームのみ表示できます。
profile_muted = ミュート中
profile_org = 組織
profile_role_admin = 管理者
profile_role_moderator = モデレーター
profile_joined = { $date }から利用
profile_following_label = フォロー中
profile_followers =
    { $count ->
       *[other] フォロワー
    }
profile_counts = フォロー数
profile_followed_by =
    { $count ->
        [1]
            { $others ->
               *[other] { $a }さんがフォロー中
            }
        [2]
            { $others ->
               *[other] { $a }さんと{ $b }さんがフォロー中
            }
       *[other]
            { $others ->
               *[other] { $a }さん、{ $b }さんほか、あなたがフォローしている{ $others }人がフォロー中
            }
    }
profile_banner = プロフィールのバナー
profile_tabs = プロフィールのセクション
profile_tab_posts = ポスト
profile_tab_replies = 返信
profile_tab_media = メディア
profile_tab_likes = いいね
profile_posts_label = ポスト
profile_empty_posts_self_title = まだポストしていません
profile_empty_posts_self_body = あなたのポストとリポストがここに表示されます。
profile_empty_posts_title = { $handle }さんはまだポストしていません
profile_empty_posts_body = ポストすると、ここに表示されます。
profile_empty_replies_title = まだ返信はありません
profile_empty_replies_body = 返信がここに表示されます。
profile_empty_media_title = まだ写真はありません
profile_empty_media_body = 画像付きのポストがここに表示されます。
profile_empty_likes_title = まだいいねはありません
profile_empty_likes_body = いいねしたポストがここに表示されます。
profile_blocked_title = { $handle }をブロックしています
profile_blocked_body = 相手のポストは表示されず、相手はあなたをフォローしたりメッセージを送ったりできません。
profile_hidden_title = これらのポストは表示できません
profile_hidden_body = { $handle }さんは、プロフィールを見られる人を制限しています。
follows_tabs = フォロー一覧
follows_tab_followers = フォロワー
follows_tab_following = フォロー中
follows_label_followers = フォロワー
follows_label_following = フォロー中
follows_empty_followers_title = まだフォロワーはいません
follows_empty_followers_body = このアカウントをフォローした人が、ここに表示されます。
follows_empty_following_title = 誰もフォローしていません
follows_empty_following_body = フォローしているアカウントが、ここに表示されます。
thread_title = ポスト
thread_doc_title = { $name }：「{ $text }」
thread_views =
    { $count ->
       *[other] 表示
    }
thread_reposts =
    { $count ->
       *[other] リポスト
    }
thread_quotes =
    { $count ->
       *[other] 引用
    }
thread_likes =
    { $count ->
       *[other] いいね
    }
thread_stats = ポストの統計
thread_replies = 返信
thread_hidden = 非表示の返信（{ $count }）
thread_hidden_note = 投稿者がこれらの返信を非表示にしました。
thread_list_likes = いいねしたユーザー
thread_list_reposts = リポストしたユーザー
thread_list_quotes = 引用
thread_list_empty = まだいません
tag_empty_title = { $tag }のポストはありません
tag_empty_body = 最初に使ってみましょう。
tag_posts_label = { $tag }のポスト
bookmarks_title = ブックマーク
bookmarks_label = ブックマークしたポスト
bookmarks_empty_title = ポストを保存して、あとで読みましょう
bookmarks_empty_body = ポストのブックマークアイコンをタップするとここに保存されます。ブックマークはあなたにしか見えません。
settings_account = アカウント
settings_account_desc = プロフィールとパスワード
settings_profile = プロフィールを編集
settings_profile_desc = 名前、自己紹介、アイコンの形、インク
settings_privacy = プライバシーと安全
settings_privacy_desc = メッセージ、見つけやすさ、ミュートワード、ブロック・ミュート中のアカウント
settings_notifications = 通知
settings_notifications_desc = 通知する内容を選択
settings_appearance = 表示
settings_appearance_desc = テーマ、インク、文字サイズ、コントラスト、動き
settings_language = 言語
settings_language_desc = 表示言語
settings_language_note = このブラウザに保存されます。ログイン中はアカウントにも保存されます。
settings_about = このインスタンスについて
settings_about_desc = ルール、規約、プライバシー、バージョン、キーボードショートカット
settings_logout = ログアウト
settings_account_profile = プロフィール
settings_account_joined = { $date }から利用
settings_account_edit = プロフィールを編集
settings_password_title = パスワードを変更
settings_password_current = 現在のパスワード
settings_password_new = 新しいパスワード
settings_password_hint = 8文字以上。他の端末はログアウトされます。
settings_password_confirm = 新しいパスワードの確認
settings_password_submit = パスワードを更新
settings_password_mismatch = 新しいパスワードが一致しません。
settings_password_updated = パスワードを更新しました。他のセッションはログアウトされました。
settings_sessions_title = 端末とセッション
settings_sessions_desc = 見覚えのないものはログアウトし、パスワードを変更してください。
settings_device_on = { $os }の{ $browser }
settings_device_unknown = 不明な端末
settings_session_current = この端末
settings_session_last_active = 最終アクティブ：{ $time }
settings_session_sign_out = ログアウト
settings_session_sign_out_device = { $device }をログアウト
settings_session_signed_out = セッションをログアウトしました
settings_sessions_revoke_all = 他のすべての端末からログアウト
settings_sessions_revoke_title = 他の端末からログアウトしますか？
settings_sessions_revoke_body = この端末以外はすべてログアウトされます。
settings_sessions_revoke_confirm = 他をログアウト
settings_sessions_revoked =
    { $count ->
       *[other] { $count }件のセッションをログアウトしました
    }
settings_profile_preview = プレビュー
settings_profile_preview_alt = アイコンのプレビュー
settings_profile_uploads = アイコンとバナーのアップロードは近日対応予定です。それまでは自動生成のアイコンとバナーが使われます。
settings_profile_details = 詳細
settings_profile_name = 表示名
settings_profile_bio = 自己紹介
settings_profile_location = 場所
settings_profile_website = ウェブサイト
settings_profile_shape = アイコンの形
settings_profile_ink = プロフィールのインク
settings_profile_save = プロフィールを保存
settings_profile_saved = プロフィールを更新しました
settings_shape_square = 四角
settings_shape_circle = 円
settings_shape_squircle = 角丸
settings_shape_octagon = 八角形
settings_ink_bone = ボーン
settings_ink_phosphor = フォスファー
settings_ink_amber = アンバー
settings_ink_cyan = シアン
settings_ink_rose = ローズ
settings_dm_title = ダイレクトメッセージ
settings_dm_desc = あなたと会話を始められる人
settings_dm_label = メッセージを送れる人
settings_dm_everyone = 全員
settings_dm_following = フォロー中のユーザー
settings_dm_none = なし
settings_dm_saved = メッセージ設定を保存しました
settings_discover_title = 見つけやすさ
settings_discoverable = おすすめと検索に表示する
settings_discoverable_hint = 正確なユーザー名では引き続き見つけられます
settings_show_client = 投稿した端末を表示する
settings_show_client_hint = 新しいポストの下に端末名を表示します
settings_words_title = ミュートワード
settings_words_desc = これらの語句や#ハッシュタグを含むポストを、タイムライン、検索、返信から非表示にします。自分のポストは非表示になりません。
settings_words_label = ミュートする語句
settings_words_placeholder = 語句や#ハッシュタグを追加
settings_words_add = ミュート
settings_words_remove = { $word }のミュートを解除
settings_words_none = ミュートワードはありません。
settings_words_limit = ミュートできる語句は最大{ $count }個です。
settings_blocked_title = ブロック中のアカウント
settings_blocked_desc = 相手はあなたをフォローしたりメッセージを送ったりできず、あなたのポストを見たり反応したりもできません。相手には通知されません。
settings_blocked_empty = ブロックしているアカウントはありません。
settings_muted_title = ミュート中のアカウント
settings_muted_desc = 相手のポストや通知は表示されません。相手は引き続きフォローやメッセージが可能です。
settings_muted_empty = ミュートしているアカウントはありません。
settings_unblock = ブロック解除
settings_unmute = ミュート解除
settings_unblock_user = { $handle }のブロックを解除
settings_unmute_user = { $handle }のミュートを解除
settings_notif_title = 通知する内容
settings_notif_desc = ミュート・ブロック中のアカウントからは通知されません。
settings_notif_like = いいね
settings_notif_like_hint = ポストにいいねされたとき
settings_notif_repost = リポスト
settings_notif_repost_hint = ポストがリポストされたとき
settings_notif_reply = 返信
settings_notif_reply_hint = 返信されたとき
settings_notif_mention = メンション
settings_notif_mention_hint = 誰かがあなたをメンションしたとき
settings_notif_quote = 引用
settings_notif_quote_hint = ポストが引用されたとき
settings_notif_follow = 新しいフォロワー
settings_notif_follow_hint = フォローされたとき
settings_desktop_title = デスクトップ通知
settings_desktop_desc = このタブがバックグラウンドにあるときだけ、システム通知として表示されます。
settings_desktop_state = 許可の状態：{ $state }
settings_desktop_allowed = 許可済み
settings_desktop_blocked = ブロック中
settings_desktop_not_asked = 未設定
settings_desktop_enable = 有効にする
settings_desktop_blocked_toast = このサイトの通知はブラウザの設定でブロックされています。
settings_desktop_unsupported = このブラウザはデスクトップ通知に対応していません。
settings_theme_title = テーマ
settings_appearance_note = この端末に保存され、すぐに反映されます。
settings_theme_mode = テーマ
settings_theme_system = システム
settings_theme_light = ライト
settings_theme_dark = ダーク
settings_theme_ink = インク
settings_theme_contrast = コントラスト
settings_contrast_normal = 標準
settings_contrast_more = 高め
settings_reading_title = 文字と動き
settings_theme_text_size = 文字サイズ
settings_theme_motion = 動き
settings_motion_system = システム
settings_motion_reduce = 減らす
settings_preview_title = プレビュー
settings_preview_text = 設定を反映すると、ポストはこのように表示されます。
settings_about_domain = ドメイン
settings_about_version = バージョン
settings_about_contact = 連絡先
settings_about_terms = 利用規約
settings_about_privacy = プライバシーポリシー
settings_about_source = ソースコード
settings_about_rules = ルール
explore_search_label = ポスト、ユーザー、タグを検索
explore_search_placeholder = ポスト、ユーザー、#タグを検索
explore_clear = 検索をクリア
explore_tips = 検索のヒント
explore_tips_title = 検索演算子
explore_op_from = 特定のアカウントのポスト
explore_op_to = 特定のアカウントへの返信やメンション
explore_op_media = 画像付きのポスト（has:poll、has:linksも可）
explore_op_since = 指定日以降のポスト
explore_op_until = 指定日以前のポスト
explore_op_phrase = この語順のフレーズ
explore_op_exclude = 特定の語句を含むポストを除外
explore_results = 検索結果
explore_tab_posts = ポスト
explore_tab_people = ユーザー
explore_tab_media = メディア
explore_people = ユーザー
explore_posts = ポスト
explore_recent = 最近の検索
explore_recent_clear = クリア
explore_trending = トレンド
explore_trend_posts =
    { $count ->
       *[other] { $compact }件のポスト
    }
explore_trends_empty = まだトレンドはありません。#ハッシュタグを使ってみましょう。
explore_suggestions = おすすめユーザー
explore_suggestions_empty = 全員をフォローしています。すごい！
explore_no_posts_title = 「{ $q }」のポストはありません
explore_no_posts_body = 別の言葉やハッシュタグを試してください。
explore_no_people_title = 「{ $q }」に一致するユーザーはいません
explore_no_people_body = 名前やユーザー名で検索してください。他のインスタンスのユーザーは@ユーザー名@インスタンスで検索できます。
explore_no_media_title = 「{ $q }」の画像はありません
explore_no_media_body = 一致する画像付きポストがここに表示されます。
notif_filter = 通知のフィルター
notif_tab_all = すべて
notif_tab_mentions = メンション
notif_empty_all_title = まだ通知はありません
notif_empty_all_body = いいね、返信、リポスト、新しいフォロワーがここに表示されます。
notif_empty_mentions_title = まだメンションはありません
notif_empty_mentions_body = あなたのポストへの返信、メンション、引用がここに表示されます。
notif_who_two = { $first }さんと{ $second }さん
notif_who_many =
    { $count ->
       *[other] { $first }さん、{ $second }さんほか{ $count }人
    }
notif_verb_like =
    { $count ->
        [one] があなたのポストにいいねしました
       *[other] があなたのポストにいいねしました
    }
notif_verb_repost =
    { $count ->
        [one] があなたのポストをリポストしました
       *[other] があなたのポストをリポストしました
    }
notif_verb_follow =
    { $count ->
        [one] があなたをフォローしました
       *[other] があなたをフォローしました
    }
notif_verb_follow_request =
    { $count ->
        [one] がフォローをリクエストしました
       *[other] がフォローをリクエストしました
    }
notif_verb_reply =
    { $count ->
        [one] があなたに返信しました
       *[other] があなたに返信しました
    }
notif_verb_mention =
    { $count ->
        [one] があなたをメンションしました
       *[other] があなたをメンションしました
    }
notif_verb_quote =
    { $count ->
        [one] があなたのポストを引用しました
       *[other] があなたのポストを引用しました
    }
notif_verb_poll =
    { $count ->
        [one] が、あなたが参加した投票を終了しました
       *[other] が、あなたが参加した投票を終了しました
    }
notif_verb_affiliation =
    { $count ->
        [one] があなたを所属に招待しました
       *[other] があなたを所属に招待しました
    }
notif_cw_snippet = ⚠ { $cw }
composer_schedule = 予約
composer_post_all = すべてポスト
composer_err_type = このファイルはtuitaで使える画像または動画ではありません（PNG、JPEG、GIF、WebP、MP4、WebM、MOV）。
composer_err_image_size = 画像が大きすぎます（最大10 MB）。
composer_err_video_size = 動画は{ $mb }MBまでです。
composer_err_max_images = 添付できる画像は最大4枚です。
composer_err_exclusive = ポストには動画、画像、投票のいずれか1つだけを付けられます。
composer_extra_placeholder = ポストを追加
composer_extra_label = スレッドのポスト{ $n }
composer_extra_remove = スレッドのポスト{ $n }を削除
composer_schedule_chip = { $time }にポスト予定
composer_schedule_clear = 予約しない
composer_add_images = 画像を追加
composer_add_video = 動画を追加
composer_add_poll = 投票を追加
composer_add_post = ポストを追加
composer_scheduled = { $time }に予約しました
composer_thread_sent = スレッド（{ $count }件）をポストしました
composer_remove_video = 動画を削除
composer_remove_image = 画像を削除
composer_uploading = アップロード中
composer_uploading_video = 動画をアップロード中… { $percent }%
composer_alt_video = この動画の説明
composer_alt_image = この画像の説明
composer_alt_label = 添付{ $index }の説明（代替テキスト）
composer_emoji = 絵文字を追加
poll_length_hours = { $n }時間
poll_length_days = { $n }日
poll_choice = 選択肢{ $n }
poll_choice_optional = 選択肢{ $n }（任意）
poll_remove_choice = 選択肢{ $n }を削除
poll_add_choice = 選択肢を追加
poll_length = 投票期間
poll_multiple_label = 複数選択を許可
poll_remove = 投票を削除
schedule_title = ポストを予約
schedule_hour = 1時間後
schedule_evening = 今夜
schedule_tomorrow = 明日の朝
schedule_week = 1週間後
schedule_window = 1分後から90日後までの時刻を選んでください。
schedule_custom = 日時を選ぶ
schedule_set = 設定
schedule_clear = 予約しない
schedule_view = 予約ポストを表示
dropzone_drop = ドロップして添付
dropzone_reject = このファイルは使えません
nav_messages = メッセージ
nav_lists = リスト
nav_scheduled = 予約済み
notify_message = @{ $handle }さんからメッセージが届きました
shortcut_go_messages = メッセージ
shortcut_go_lists = リスト
cropper_stage = 切り抜き範囲です。ドラッグで画像を動かせます。矢印キーで微調整、プラスとマイナスで拡大・縮小できます。
cropper_hint = ドラッグで位置を調整。ピンチ、スクロール、スライダーで拡大縮小。
cropper_zoom = ズーム
cropper_zoom_in = 拡大
cropper_zoom_out = 縮小
cropper_rotate = 回転
cropper_reset = リセット
cropper_apply = 適用
image_field_avatar = プロフィール画像
image_field_banner = バナー
image_field_edit_avatar = プロフィール画像を編集
image_field_edit_banner = バナーを編集
image_field_change = 変更
image_field_remove = 削除
image_field_hint = PNG、JPEG、GIF、WebP（10 MBまで）。GIFは静止画になります。
image_field_not_image = このファイルはtuitaで使える画像ではありません（PNG、JPEG、GIF、WebP）。
image_field_too_large = 画像が大きすぎます（最大10 MB）。
image_field_uploading = アップロード中
image_field_saved = 画像を保存しました。
image_field_removed = 画像を削除しました。
edit_title = ポストを編集
edit_note = ポストしてから30分間は編集できます。編集されたことと以前の版は、他のユーザーにも表示されます。
edit_save = 保存
edit_saved = ポストを更新しました
edit_edited = 編集済み
edit_history_title = 編集履歴
edit_history_current = 現在のバージョン
edit_history_earlier = 以前のバージョン
edit_history_original = オリジナル
report_post_title = ポストを通報
report_user_title = { $handle }を通報
report_intro = どのような問題ですか？このインスタンスのモデレーターが通報を確認します。{ $handle }さんには、誰が通報したかは伝わりません。
report_reason = 理由
report_note = その他（任意）
report_send = 通報を送信
report_sent = ありがとうございます。通報はモデレーターに送信されました。
report_duplicate = すでに通報済みです。モデレーターが確認します。
report_spam = スパム
report_spam_body = 迷惑な広告、詐欺、繰り返しや誤解を招く内容
report_harassment = 嫌がらせ
report_harassment_body = 特定の人を標的にした攻撃、いじめ、脅迫
report_hate = ヘイト
report_hate_body = 属性を理由に人を攻撃している
report_violence = 暴力または自傷行為
report_violence_body = 脅迫、暴力の美化、自傷の助長
report_misinformation = 誤情報
report_misinformation_body = 害を及ぼしうる虚偽の主張
report_impersonation = なりすまし
report_impersonation_body = 他人になりすましている
report_other = その他
report_other_body = その他の方法でルールに違反している
post_edit = ポストを編集
post_edit_history = 編集履歴
post_report = ポストを通報
post_hide_reply = 返信を非表示
post_unhide_reply = 返信を再表示
post_share_menu = 共有…
post_reply_hidden = 非表示の返信
post_reply_hidden_toast = 返信を非表示にしました
post_reply_unhidden_toast = 返信を再表示しました
sensitive_label = センシティブなメディア
sensitive_show = 表示
sensitive_hide = センシティブなメディアを隠す
media_label =
    { $count ->
       *[other] 添付{ $count }件
    }
media_video = 動画
media_open = 画像を開く（{ $index }／{ $count }）
lightbox_title = メディアビューアー
lightbox_prev = 前へ
lightbox_next = 次へ
poll_vote = 投票
poll_your_vote = あなたの投票
poll_votes =
    { $count ->
       *[other] { $compact }票
    }
poll_final = 最終結果
poll_multiple = 複数選択
poll_left_minutes = 残り{ $n }分
poll_left_hours = 残り{ $n }時間
poll_left_days = 残り{ $n }日
pull_refresh = 引き下げて更新
messages_title = メッセージ
messages_new = 新しいメッセージ
messages_label = 会話
messages_empty_title = 会話を始めましょう
messages_empty_body = 送受信したメッセージがここに表示されます。
messages_you_prefix = あなた：{ $text }
messages_unread = 未読{ $count }件
messages_new_search = ユーザーを検索
messages_new_results = ユーザー
messages_new_none = 見つかりませんでした。
chat_load_older = 以前のメッセージを読み込む
chat_intro = ここが会話の始まりです。
chat_label = { $name }さんとのメッセージ
chat_delete = 削除
chat_seen = 既読
chat_delete_title = このメッセージを削除しますか？
chat_delete_body = あなたと相手の両方から削除されます。
chat_doc_title = { $name }さんとのチャット
chat_error_title = この会話を開けませんでした
chat_placeholder = メッセージを入力
chat_input_label = メッセージ
chat_send = 送信
lists_title = リスト
lists_new = 新しいリスト
lists_edit = リストを編集
lists_label = あなたのリスト
lists_empty_title = まだリストはありません
lists_empty_body = ユーザーをリストにまとめて、そのポストだけを読めます。
lists_members =
    { $count ->
       *[other] { $compact }人のメンバー
    }
lists_private = 非公開
lists_name = 名前
lists_description = 説明
lists_private_switch = 非公開リスト
lists_save = 保存
lists_picker_title = { $handle }をリストに追加
lists_picker_none = まだリストがありません。
lists_delete = リストを削除
lists_delete_title = このリストを削除しますか？
lists_delete_body = 「{ $name }」を削除します。リスト内のユーザーには影響しません。
lists_by = { $handle }さんのリスト
lists_tab_posts = ポスト
lists_tab_members = メンバー
lists_tabs = リストのセクション
lists_error_title = このリストを開けませんでした
lists_posts_label = リストのポスト
lists_posts_empty_title = まだ何もありません
lists_posts_empty_body = このリストのメンバーのポストがここに表示されます。
lists_members_label = リストのメンバー
lists_members_empty_title = メンバーはいません
lists_members_empty_body = プロフィールからユーザーを追加できます。
lists_remove = 削除
scheduled_title = 予約ポスト
scheduled_label = 予約ポスト
scheduled_status_pending = 予約済み
scheduled_status_published = ポスト済み
scheduled_status_failed = 失敗
scheduled_cw = コンテンツ警告：{ $text }
scheduled_poll = { $count }択の投票、期間{ $hours }時間
scheduled_change_time = 時刻を変更
scheduled_post_now = 今すぐポスト
scheduled_remove = 削除
scheduled_window_error = 1分後から90日後までの時刻を選んでください。
scheduled_when = ポストする時刻
scheduled_zone = タイムゾーン：{ $zone }
scheduled_save = 保存
scheduled_posted = ポストしました。
scheduled_cancel_title = この予約ポストをキャンセルしますか？
scheduled_cancel_body = ポストされません。
scheduled_cancel_confirm = ポストを破棄
scheduled_empty_title = 予約はありません
scheduled_empty_body = 予約したポストは、時刻になるまでここで待機します。
profile_message = メッセージ
profile_add_to_lists = リストに追加
media_alt = ALT
profile_report = { $handle }を通報
chart_show_table = { $title }を表で表示
chart_col_day = 日
chart_col_hour = 時（UTC）
chart_empty = { $title }：まだ表示するものがありません。
chart_bar_summary = { $title }：合計{ $total }、{ $label }が最多（{ $peak }）。
chart_spark_summary = { $title }：合計{ $total }、{ $label }は{ $last }。
chart_heat_summary = { $title }：合計{ $total }、{ $label }の{ $hour }が最も多い（{ $peak }）。
chart_heat_less = 少ない
chart_heat_more = 多い
announce_region = お知らせ
announce_dismiss = お知らせを閉じる
announce_more = 続きを読む
announce_tone_info = お知らせ
announce_tone_success = うれしいお知らせ
announce_tone_warning = 警告
admin_stat_people = ユーザー
admin_stat_people_sub = 今週{ $count }人がアクティブ
admin_stat_posts_today = ポスト（24時間）
admin_stat_posts_total = 合計{ $count }件
admin_stat_reports = 未対応の通報
admin_stat_reports_open = 要確認
admin_stat_reports_clear = 問題なし
admin_stat_signups_today = 本日の新規登録
admin_stat_signups_sub = 14日間で{ $count }件
admin_stat_suspended = 凍結中
admin_stat_suspended_sub = アカウント
admin_chart_posts = 1日あたりのポスト数
admin_chart_signups = 1日あたりの新規登録数
admin_chart_reports = 1日あたりの通報数
admin_chart_heat = 曜日と時間帯ごとのアクティビティ
nav_admin = 管理
admin_title = 管理
admin_sections = 管理のセクション
admin_tab_overview = 概要
admin_tab_reports = 通報
admin_tab_users = ユーザー
admin_tab_instance = インスタンス
admin_tab_federation = 連合
admin_tab_announcements = お知らせ
admin_tab_invites = 招待
admin_tab_filter = コンテンツフィルター
admin_tab_audit = 監査ログ
admin_denied_title = スタッフ専用
admin_denied_body = この画面は、このインスタンスの管理者とモデレーター向けです。
admin_denied_home = ホームへ
admin_unknown = 不明
admin_tag_active = アクティブ
admin_tag_suspended = 凍結中
admin_tag_deleted = 削除済み
admin_tag_org = 組織
admin_audit_system = システム
admin_audit_empty = まだ記録はありません
admin_report_status = 通報の状態
admin_report_open = 未対応
admin_report_resolved = 対応済み
admin_reports_empty_open = 未対応の通報はありません
admin_reports_empty_open_body = ポストやアカウントが通報されると、ここに表示されます。
admin_reports_empty_resolved = 対応済みの通報はまだありません
admin_report_by = { $handle }さんが通報
admin_report_same_target = 未対応の通報{ $count }件
admin_report_media =
    { $count ->
       *[other] 添付{ $count }件
    }
admin_report_poll = 投票あり
admin_report_dismiss = 閉じる
admin_report_delete_post = ポストを削除
admin_report_suspend = アカウントを凍結
admin_report_delete_suspend = 削除して凍結
admin_report_confirm_title = この対応を実行しますか？
admin_report_confirm_body = { $action }。この操作は監査ログに記録されます。
admin_report_confirm = 実行
admin_report_resolution = { $handle }さんが{ $action }・{ $time }
admin_res_dismiss = 却下しました
admin_res_delete_post = ポストを削除しました
admin_res_suspend_user = アカウントを凍結しました
admin_res_delete_and_suspend = ポストを削除し、アカウントを凍結しました
admin_users_search = ユーザーを検索
admin_users_search_placeholder = 名前またはユーザー名
admin_users_show = 表示
admin_users_empty = ユーザーが見つかりません
admin_filter_local = ローカル
admin_filter_remote = リモート
admin_filter_staff = スタッフ
admin_filter_verified = 認証済み
admin_filter_suspended = 凍結中
admin_filter_all = 全員
admin_user_details = { $handle }の詳細
admin_user_menu = { $handle }を管理
admin_user_posts =
    { $count ->
       *[other] { $compact }件のポスト
    }
admin_user_followers =
    { $count ->
       *[other] フォロワー{ $compact }人
    }
admin_user_joined = { $time }に参加
admin_user_active = { $time }にアクティブ
admin_user_open_reports =
    { $count ->
       *[other] 未対応の通報{ $compact }件
    }
admin_act_verify = 認証する
admin_act_unverify = 認証を解除
admin_act_org = 組織にする
admin_act_unorg = 組織の設定を解除
admin_act_role_user = スタッフ権限を解除
admin_act_role_moderator = モデレーターにする
admin_act_role_admin = 管理者にする
admin_act_suspend = 凍結
admin_act_unsuspend = 凍結を解除
admin_act_purge = すべてのポストを削除
admin_act_rename = ユーザー名を変更
admin_act_reset_name = 表示名をリセット
admin_act_clear_bio = 自己紹介を消去
admin_act_delete = アカウントを削除
admin_done_verified = { $handle }を認証しました
admin_done_unverified = 認証を解除しました
admin_done_org = { $handle }を組織にしました
admin_done_unorg = 組織の設定を解除しました
admin_done_role = 権限を更新しました
admin_done_suspended = { $handle }を凍結しました
admin_done_unsuspended = { $handle }の凍結を解除しました
admin_done_purged =
    { $count ->
       *[other] { $count }件のポストを削除しました
    }
admin_done_name_reset = 表示名をリセットしました
admin_done_bio_cleared = 自己紹介を消去しました
admin_done_deleted = { $handle }を削除しました
admin_done_renamed = { $handle }に変更しました
admin_role_phrase_user = 一般ユーザー
admin_role_phrase_moderator = モデレーター
admin_role_phrase_admin = 管理者
admin_role_title = { $handle }の権限を変更しますか？
admin_role_body = { $role }になります。
admin_role_confirm = 権限を変更
admin_unorg_title = { $handle }の組織の設定を解除しますか？
admin_unorg_body = すべての所属関係が終了します。
admin_unorg_confirm = 削除
admin_suspend_title = { $handle }を凍結しますか？
admin_suspend_body = ログアウトされ、凍結を解除するまでコンテンツは非表示のままになります。
admin_suspend_confirm = 凍結
admin_purge_title = { $handle }のポストをすべて削除しますか？
admin_purge_body = この操作は取り消せません。
admin_purge_confirm = すべて削除
admin_reset_name_title = { $handle }の表示名をリセットしますか？
admin_reset_name_body = ユーザー名に置き換えられます。
admin_reset_name_confirm = リセット
admin_delete_title = { $handle }を削除しますか？
admin_delete_body = ポスト、フォロー、メッセージが削除され、アカウントは匿名化されます。この操作は取り消せません。
admin_delete_confirm = アカウントを削除
admin_rename_title = { $handle }のユーザー名を変更
admin_rename_note = 古いユーザー名へのリンクは使えなくなります。
admin_rename_handle = 新しいユーザー名
admin_rename_reset_name = 表示名もリセットする
admin_rename_save = ユーザー名を変更
admin_detail_title = アカウントの詳細
admin_detail_invite = 招待 { $code }
admin_detail_posts = ポスト
admin_detail_followers = フォロワー
admin_detail_following = フォロー中
admin_detail_open_reports = 未対応の通報
admin_detail_sessions = セッション
admin_detail_passkeys = パスキー
admin_detail_tokens = APIトークン
admin_detail_joined = { $time }から利用
admin_detail_recent_posts = 最近のポスト
admin_detail_no_posts = ポストはありません。
admin_detail_reports = このアカウントに関する通報
admin_detail_no_reports = 通報はありません。
admin_detail_history = モデレーション履歴
admin_detail_nothing = まだありません。
admin_instance_title = インスタンス
admin_instance_name = インスタンス名
admin_instance_description = 説明
admin_instance_contact = 連絡先メールアドレス
admin_instance_contact_hint = 利用規約とプライバシーのページに表示されます
admin_instance_min_age = 最低年齢
admin_instance_rules = ルール
admin_instance_rules_hint = 1行に1つのルール
admin_instance_preview = 規約をプレビュー
admin_instance_save = 保存
admin_instance_saved = インスタンスの設定を保存しました
admin_instance_template_note = 利用規約とプライバシーポリシーは、これらの値を使うテンプレートです。インスタンスを一般公開する前に、お住まいの地域の法令に合わせて確認してください。
admin_signups_title = 新規登録
admin_signups_desc = このインスタンスでアカウントを作成できる人
admin_signups_open = 公開
admin_signups_open_hint = 誰でもアカウントを作成できます。
admin_signups_invite = 招待制
admin_signups_invite_hint = 「招待」タブの招待コードが必要です。
admin_signups_closed = 停止中
admin_signups_closed_hint = 誰も登録できません。
admin_filter_title = コンテンツフィルター
admin_filter_desc = 下に語句を追加するまで、何もブロックされません。ブロック語句は、ユーザー名、表示名、場所、自己紹介、ポスト、リスト名に適用され、偽装した表記にも対応します。「admin」などの予約済みユーザー名は登録できません。
admin_filter_blocked = ブロックする語句
admin_filter_blocked_hint = 1行に1つ、語句の途中でも一致します
admin_filter_allowed = 許可する語句
admin_filter_allowed_hint = ブロック語句の例外、1行に1つ
admin_filter_reserved = 追加の予約済みユーザー名
admin_filter_reserved_hint = 1行に1つ
admin_filter_save = フィルターを保存
admin_filter_saved = フィルターを保存しました
admin_filter_field_handle = ユーザー名
admin_filter_field_name = 名前
admin_filter_field_location = 場所
admin_filter_field_bio = 自己紹介
admin_scan_title = アカウントをスキャン
admin_scan_desc = ユーザー名、名前、自己紹介がフィルターに該当するアカウントを探します。
admin_scan_run = 今すぐスキャン
admin_scan_clean = フィルターに該当するアカウントはありません。
admin_scan_found =
    { $count ->
       *[other] 確認が必要なアカウントが{ $count }件あります
    }
admin_scan_reason = { $field }に{ $reason }が含まれています
admin_ann_title = 新しいお知らせ
admin_ann_desc = 期限が切れるか終了するまで、全員の画面の上部にバナーを表示します。ユーザーは閉じることができます。
admin_ann_text = メッセージ
admin_ann_link = リンク
admin_ann_link_hint = 任意：https://… または /path
admin_ann_tone = スタイル
admin_ann_tone_info = 情報
admin_ann_tone_success = うれしいお知らせ
admin_ann_tone_warning = 警告
admin_ann_duration = 期間
admin_ann_days =
    { $count ->
       *[other] { $count }日間
    }
admin_ann_week = 1週間
admin_ann_until_ended = 終了するまで
admin_ann_publish = 公開
admin_ann_published = お知らせを公開しました
admin_ann_list = これまでのお知らせ
admin_ann_none = お知らせはまだありません。
admin_ann_end = 終了
admin_ann_ended = 終了済み
admin_ann_expired = 期限切れ
admin_ann_inactive = 非表示
admin_ann_until = { $date }まで
admin_inv_title = 招待コード
admin_inv_desc = 新規登録が招待制のあいだ、特定の人が参加できるようにします。
admin_inv_note = メモ（誰向けか）
admin_inv_uses = 使用回数
admin_inv_use_count =
    { $count ->
       *[other] { $count }回
    }
admin_inv_expiry = 有効期限
admin_inv_week = 1週間後
admin_inv_days =
    { $count ->
       *[other] { $count }日後
    }
admin_inv_never = なし
admin_inv_create = コードを作成
admin_inv_created = コード{ $code }を作成しました
admin_inv_created_copied = コード{ $code }を作成してコピーしました
admin_inv_list = コード
admin_inv_none = 招待コードはまだありません。
admin_inv_state_active = 有効
admin_inv_state_revoked = 取り消し済み
admin_inv_state_used = 使用済み
admin_inv_state_expired = 期限切れ
admin_inv_used = { $uses }／{ $max }回使用
admin_inv_expires = { $date }に期限切れ
admin_inv_copy = コード{ $code }をコピー
admin_inv_copied = コードをコピーしました
admin_inv_copy_failed = コピーできませんでした。コードは{ $code }です。
admin_inv_revoke = 無効にする
admin_inv_revoke_title = この招待を取り消しますか？
admin_inv_revoke_body = すでにこの招待で参加した人のアカウントはそのまま残ります。
settings_devices = 端末とセッション
settings_devices_desc = ログイン中の場所を確認し、リモートでログアウト
settings_passkeys = パスキー
settings_passkeys_desc = 指紋、顔、画面ロック、セキュリティキーでログイン
settings_affiliation = 所属
settings_affiliation_desc = 所属している組織、または組織のアカウント
settings_bots = ボットとAPI
settings_bots_desc = APIトークンと「自動化」ラベル
settings_saved = 保存しました
passkey_title = あなたのパスキー
passkey_desc = パスワードの代わりに、指紋、顔、画面ロック、セキュリティキーでログインします。パスキーはフィッシングされず、当方のサーバーに秘密情報は保存されません。
passkey_none = まだパスキーはありません。
passkey_add = パスキーを追加
passkey_added = パスキー「{ $name }」を追加しました
passkey_default_name = パスキー
passkey_added_ago = { $time }に追加
passkey_used_ago = 最終使用：{ $time }
passkey_never_used = 未使用
passkey_rename = 名前を変更
passkey_rename_label = パスキー{ $name }の名前を変更
passkey_rename_title = パスキーの名前を変更
passkey_name = 名前
passkey_rename_save = 保存
passkey_remove = 削除
passkey_remove_label = パスキー{ $name }を削除
passkey_remove_title = 「{ $name }」を削除しますか？
passkey_remove_body = このパスキーではログインできなくなります。端末やパスワードマネージャーからも削除することをおすすめします。
passkey_removed = パスキーを削除しました
passkey_unsupported = このブラウザでは、このアドレスでパスキーを使えません。
passkey_needs_domain = パスキーを使うには、このサイトにIPアドレスではなくドメイン名が必要です。
passkey_already_here = この端末には、このアカウントのパスキーがすでにあります。
token_scope_read = 読み取り
token_scope_write = 投稿と反応
token_scope_messages = ダイレクトメッセージ
token_scope_read_hint = タイムライン、通知、プロフィール、検索、リアルタイムストリーム
token_scope_write_hint = ポスト、削除、いいね、リポスト、ブックマーク、フォロー、アップロード
token_scope_messages_hint = ダイレクトメッセージの読み取りと送信
token_title = APIトークン
token_desc = トークンを使うと、スクリプトやボットがAPI経由であなたのアカウントを利用できます。パスワードと同様に扱ってください。トークンを持つ人は権限の範囲であなたとして操作できます。
token_none = まだトークンはありません。
token_name = トークン名
token_name_hint = 例：天気ボット
token_scopes = スコープ
token_create = トークンを作成
token_used_ago = 最終使用：{ $time }
token_never_used = 未使用
token_revoke = 無効にする
token_revoke_label = トークン{ $name }を無効化
token_revoke_title = 「{ $name }」を無効化しますか？
token_revoke_body = このトークンを使っているものはすべて動かなくなります。
token_revoked = トークンを無効化しました
token_secret_title = 新しいトークン
token_secret_warning = 今すぐコピーしてください。セキュリティのため再表示されません。
token_secret_label = 新しいAPIトークン
token_copy = コピー
token_copied = トークンをコピーしました
token_copy_failed = コピーできませんでした。トークンを選択して手動でコピーしてください。
token_done = 完了
bot_title = 自動化アカウント
bot_desc = 名前の横に「自動化」ラベルを表示し、ボットが投稿していることがわかるようにします。
bot_switch = これは自動化アカウントです
bot_owner = 運営者
bot_owner_hint = 運営する個人または組織のユーザー名。任意です。
bot_owner_save = 保存
bot_docs = 開発者向けドキュメント
bot_docs_desc = エンドポイント、リアルタイムイベント、サンプルボット
aff_yours_title = あなたの所属
aff_yours_desc = 組織から、名前の横にその組織のバッジを表示するよう招待されることがあります。承認するまで何も変わらず、いつでも脱退できます。
aff_none = 組織に所属していません。
aff_invites_title = 招待
aff_accept = 承認
aff_decline = 辞退
aff_leave = 脱退
aff_leave_title = この組織から脱退しますか？
aff_leave_body = プロフィールから組織のバッジが外れます。
aff_remove_title = { $handle }を削除しますか？
aff_remove_body = 相手のプロフィールからあなたのバッジが外れます。
aff_remove = 削除
aff_remove_label = { $handle }を削除
aff_ended = 所属を終了しました
aff_declined = 招待を辞退しました
aff_accepted = 所属を追加しました
aff_invited = 招待を送信しました
aff_org_title = 所属メンバー
aff_org_desc = ユーザーを招待して、名前の横にあなたのバッジを表示できます。相手の承認が必要です。
aff_handle = ユーザー名
aff_label = ラベル
aff_label_hint = 任意（例：「エンジニア」）
aff_invite = 招待を送信
aff_members_none = 所属メンバーはまだいません。
aff_pending = 招待済み
aff_not_org = 組織の方は、このインスタンスの管理者にアカウントを組織として設定してもらってください。
auth_passkey = パスキーでログイン
auth_or = または
auth_invite = 招待コード
auth_invite_hint = このインスタンスは招待制です。
auth_invite_required = 受け取った招待コードを入力してください。
landing_developers = 開発者向け
landing_invite = 新規登録は招待制です。コードをお持ちの方は、アカウントを作成してください。
dev_title = 開発者向け
dev_hero = ボットとAPI
dev_hero_sub = { $name }向けのボット、スクリプト、連携を作りましょう
dev_intro_h = { $name }向けに作る
dev_intro_p = tuitaアプリの機能はすべて小さなJSON APIを通して動いており、ボットやスクリプトからも使えます。必要なのは、{ $name }のアカウントと個人用のAPIトークンだけです。アプリの登録もOAuthの手続きも不要です。
dev_intro_1 = ボット用のアカウントを作成するか、自分のアカウントを使います。
dev_intro_2 = 設定の「ボットとAPI」で「これは自動化アカウントです」をオンにすると「自動化」ラベルが表示されます。運営者も入力してください。
dev_intro_3 = 必要なスコープでトークンを作成し、秘密にしておきます。
dev_auth_h = 認証
dev_auth_p = トークンをAuthorizationヘッダーで送ります。アップロード（multipart）を除き、すべてのリクエストとレスポンスはJSON（UTF-8）です。
dev_auth_prefix = トークンはtuita_の後に、英数字、ハイフン、アンダースコア43文字が続きます。保存されるのはハッシュだけなので、紛失したトークンは再表示できません。新しく作成してください。トークンには、次のスコープが1つ以上含まれます：
dev_auth_refused = トークンでは、パスワード、セッション、トークン、パスキーの変更、アカウントのエクスポートや削除、管理APIの利用はできません。これらはウェブサイトでの通常のログインが必要で、403を返します。
dev_auth_errors = エラーは、errorメッセージと4xxステータスのJSONで返されます。401はトークンが誤っているか無効化済み、403はスコープ不足または拒否されたルート、429にはRetry-Afterヘッダーが付きます。
dev_post_h = 最初のポスト
dev_post_p = まず POST /api/v1/media（multipart）で画像や動画をアップロードし、mediaIdsにIDを指定して添付します。返信にはreplyTo、引用にはquoteOfを指定します。
dev_endpoints_h = エンドポイント
dev_endpoints_intro = 波括弧のパスはプレースホルダーです。一覧のページ送りは、?before= に前のページの次の値を指定します。limitは1〜40です。スコープ列は、トークンに必要なスコープです。
dev_col_method = メソッド
dev_col_path = パス
dev_col_scope = スコープ
dev_col_what = 内容
dev_ep_me = トークンの持ち主のアカウント
dev_ep_patch_me = そのアカウントのプロフィールと設定を変更
dev_ep_bot = 「自動化」ラベルのオン・オフと、ボットの運営者の指定
dev_ep_following = フォロー中のユーザーのホームタイムライン
dev_ep_foryou = 「おすすめ」タイムライン。ページ送りは ?cursor=
dev_ep_notifications = 通知（?filter=mentions で返信、メンション、引用）
dev_ep_post = ポストとそのスレッド、返信
dev_ep_user = プロフィール（他のサーバーのアカウントは handle@domain）
dev_ep_user_posts = ユーザーのポスト（?tab=replies、media、likes。mediaでは?kind=photoまたはvideoも指定可）
dev_ep_search = ポスト、ユーザー、メディアを検索（from:、has:media などの演算子が使えます）
dev_ep_trends = 過去1週間で最も使われたタグ
dev_ep_stream = リアルタイムイベント（Server-Sent Events）
dev_ep_create = ポストを書く
dev_ep_thread = 2〜25件のポストをスレッドとして書く
dev_ep_delete = 自分のポストを削除
dev_ep_like = ポストにいいね（取り消しはDELETE）。/repost と /bookmark も同様
dev_ep_follow = ユーザーをフォロー（解除はDELETE）
dev_ep_media = 画像や動画をmultipartでアップロード。レスポンスに添付用のIDが含まれます
dev_ep_schedule = ポストを予約
dev_ep_report = ポストやアカウントをモデレーターに通報
dev_ep_conversations = ダイレクトメッセージの会話一覧
dev_ep_message = ダイレクトメッセージを送信。本文はtextフィールドを持つJSON
dev_realtime_h = リアルタイムイベント
dev_realtime_p = GET /api/v1/stream は Server-Sent Events のストリームです。いいね、リポスト、フォロー、返信、メンション、引用ごとにnotificationイベント、ダイレクトメッセージにmessageイベント、未読数のバッジを送ります。25秒ごとにコメント行を送り、5秒後の再試行をクライアントに指示します。接続が切れたら再接続してください。
dev_example_h = 例：メンションに答えるボット
dev_example_node = Node 22以降、パッケージ不要：
dev_example_python = requestsだけを使った、Pythonでの同じ例：
dev_limits_h = 制限
dev_limit_rate = 各トークンは10分あたり600リクエストまで送れます。上限を超えると、サーバーはRetry-Afterヘッダー付きの429を返します。
dev_limit_tokens = 1つのアカウントで持てるトークンは最大20個で、1時間に作成できるのも最大20個です。
dev_limit_posting = ポスト、フォロー、通報などの操作には、アカウントごとに別の制限があります。
dev_rules_h = ボットのルール
dev_rule_1 = 「自動化」ラベルをオンにし、運営者を明記してください。
dev_rule_2 = 返信やメッセージは、希望した人だけに送ってください。ボットにメンションした、フォローした、先にメッセージを送った人が対象です。一方的なメンションやDMは送らないでください。
dev_rule_3 = 控えめに使い、上記の制限を大きく下回る範囲にとどめてください。
dev_rule_4 = インスタンスの規約とルールに従ってください。モデレーターは、他のアカウントと同様にボットを凍結することがあります。
admin_act_log_admin_bootstrap = 最初の管理者を設定
admin_act_log_announcement_create = お知らせを公開
admin_act_log_announcement_end = お知らせを終了
admin_act_log_instance_settings = インスタンスの設定を変更
admin_act_log_invite_create = 招待を作成
admin_act_log_invite_revoke = 招待を取り消し
admin_act_log_post_delete = ポストを削除
admin_act_log_report_dismiss = 通報を却下
admin_act_log_user_delete = アカウントを削除
admin_act_log_user_org = 組織に設定
admin_act_log_user_unorg = 組織の設定を解除
admin_act_log_user_purge_posts = すべてのポストを削除
admin_act_log_user_rename = ユーザー名を変更
admin_act_log_user_role = 権限を変更
admin_act_log_user_suspend = アカウントを凍結
admin_act_log_user_unsuspend = アカウントの凍結を解除
admin_act_log_user_unverify = 認証を解除
admin_act_log_user_verify = アカウントを認証
admin_act_log_domain_block = インスタンスをブロック
admin_act_log_domain_unblock = インスタンスのブロックを解除
admin_act_log_federation_retry = 配信の再試行を要求
admin_fed_stat_domains = 既知のインスタンス
admin_fed_stat_domains_sub = このインスタンスが認識
admin_fed_stat_accounts = リモートアカウント
admin_fed_stat_accounts_sub = 他のインスタンスから取得
admin_fed_stat_posts = リモートポスト
admin_fed_stat_posts_sub = ローカルに保存
admin_fed_stat_queue = 待機中
admin_fed_stat_queue_sub = 配信待ち
admin_fed_queue_title = 配信キュー
admin_fed_queue_desc = 他のインスタンスへの到達を待っている署名済みアクティビティです。失敗したものは間隔を広げて再試行され、12回失敗すると破棄されます。
admin_fed_queue_empty = 待機中のものはありません。すべての配信が完了しました。
admin_fed_queue_waiting =
    { $count ->
       *[other] 配信待ち{ $compact }件
    }
admin_fed_queue_due = 今すぐ対象：{ $count }件
admin_fed_queue_oldest = 最も古い待機：{ $date }
admin_fed_retry = 今すぐ再試行
admin_fed_retry_done =
    { $count ->
       *[other] { $compact }件の配信をすぐに再試行します。
    }
admin_fed_failing = 配信に失敗しているインスタンス
admin_fed_failing_none = 失敗しているインスタンスはありません。
admin_fed_failing_count =
    { $count ->
       *[other] { $compact }件の配信
    }
admin_fed_failing_attempts =
    { $count ->
       *[other] { $compact }回試行
    }
admin_fed_failing_next = 次の試行：{ $date }
admin_fed_failing_error = 直近のエラー
admin_fed_failing_no_error = エラーの記録はありません
admin_fed_actor_title = インスタンスのアクター
admin_fed_actor_desc = 他のインスタンスは、このインスタンスが署名したリクエストをこの鍵で検証します。
admin_fed_actor_id = アクター
admin_fed_actor_key = 鍵ID
admin_fed_actor_fingerprint = SHA-256フィンガープリント
admin_fed_actor_copy = フィンガープリントをコピー
admin_fed_actor_copied = フィンガープリントをコピーしました
admin_fed_actor_copy_failed = コピーできませんでした。フィンガープリントは{ $fingerprint }です
admin_fed_blocks_title = ブロック中のインスタンス
admin_fed_blocks_desc = 「サイレンス」は、インスタンスのアカウントを公開タイムラインと検索から隠します。「凍結」はあらゆる場所で隠し、送られてくるものを破棄し、そのインスタンスへの配信も止めます。
admin_fed_domain = ドメイン
admin_fed_domain_hint = example.social、またはそのサイトのページへのリンク
admin_fed_severity = 重大度
admin_fed_silence = サイレンス
admin_fed_suspend = 凍結
admin_fed_reason = 理由
admin_fed_reason_hint = 任意、スタッフにのみ表示されます
admin_fed_block = インスタンスをブロック
admin_fed_blocked = { $domain }をブロックしました
admin_fed_none = ブロック中のインスタンスはありません。
admin_fed_list = ブロック一覧
admin_fed_row_accounts =
    { $count ->
       *[other] 既知のアカウント{ $compact }件
    }
admin_fed_row_no_reason = 理由の記載なし
admin_fed_row_changed = { $domain }を{ $severity }に設定しました
admin_fed_remove = 削除
admin_fed_remove_label = { $domain }のブロックを解除
admin_fed_remove_title = { $domain }のブロックを解除しますか？
admin_fed_remove_body = アカウントとポストが再び表示され、配信も再開されます。
admin_fed_removed = { $domain }のブロックを解除しました
remote_domain_title = { $domain }のアカウント
remote_view_original = { $domain }で表示
visibility_unlisted = 未収載
visibility_unlisted_hint = 公開タイムラインには表示されません
visibility_followers = フォロワーのみ
visibility_followers_hint = フォロワーだけが見られます
visibility_direct = ダイレクト
visibility_direct_hint = メンションされた人だけが見られます
follow_requested = リクエスト済み
follow_cancel_request = フォローリクエストを取り消す
follow_requested_toast = { $handle }にフォローリクエストを送りました
follow_cancelled_toast = フォローリクエストを取り消しました
profile_locked = フォロー承認制
profile_locked_hint = フォローリクエストには、このアカウントの承認が必要です。
profile_original = { $domain }でプロフィールを表示
profile_remote_note = { $domain }のコピーです。数値とポストは、このインスタンスが確認した範囲のものです。
remote_lookup_loading = { $domain }で{ $handle }を検索中…
remote_lookup_notfound_title = アカウントが見つかりません
remote_lookup_notfound_body = { $handle }は存在しないか、{ $domain }が公開していません。
remote_lookup_failed_title = { $handle }を読み込めませんでした
explore_lookup = { $target }を検索中…
explore_lookup_empty_body = アカウントまたはポストが見つかりませんでした。相手のインスタンスがオフラインか、公開していない可能性があります。
language_label = 言語
oauth_title = アプリを承認
oauth_loading = リクエストを確認中…
oauth_wants = このアプリは、あなたのアカウント{ $handle }を使おうとしています。
oauth_name_warning = アプリ名は誰でも自由に付けられます。信頼できるアプリだけを承認してください。
oauth_website = ウェブサイト
oauth_allow = 許可される操作
oauth_scope_read = プロフィール、ポスト、フォロー、リスト、タイムライン、通知、およびエンドツーエンドで暗号化されていないダイレクトメッセージの読み取り。
oauth_scope_write = あなたに代わってポスト、編集、削除、いいね、フォロー、ブロック、ミュート、プロフィールと設定の変更。
oauth_scope_messages = ダイレクトメッセージの読み取りと送信。
oauth_push_note = プッシュ通知には対応していません。要求するアプリにも提供されません。
oauth_redirect = 回答後の移動先
oauth_redirect_oob = アプリにはリダイレクトされません。ここに表示されるコードをアプリに貼り付けてください。
oauth_approve = 承認
oauth_deny = 拒否
oauth_switch = 別のアカウントを使う
oauth_sent_approved = 承認しました。{ $host }に戻ります。何も起きない場合は、このタブを閉じてください。
oauth_sent_denied = 拒否しました。{ $host }に戻ります。何も起きない場合は、このタブを閉じてください。
oauth_denied = 拒否しました。アプリには何も共有されていません。
oauth_code_title = 承認コード
oauth_code_body = このコードをアプリに貼り付けてください。1回だけ使え、10分で期限切れになります。
oauth_code_copy = コードをコピー
oauth_code_copied = コードをコピーしました
oauth_code_copy_failed = コピーできませんでした。コードを選択して手動でコピーしてください。
oauth_error_title = このリクエストは承認できません
oauth_error_note = アプリには何も送信されていません。
oauth_error_invalid_request = リクエストの形式が正しくないか、アプリが登録していないアドレスへの戻りを要求しています。アプリに戻って、もう一度お試しください。
oauth_error_invalid_client = このアプリはここに登録されていません。
oauth_error_invalid_scope = アプリが、tuitaにないアクセス権、または登録した範囲を超えるアクセス権を求めています。
oauth_error_unsupported_response_type = アプリが、tuitaが対応していない種類のログインを求めています。
oauth_error_rate = リクエストへの回答が多すぎます。数分待ってから、もう一度お試しください。
oauth_error_unreachable = tuitaに接続できませんでした。接続を確認して、もう一度お試しください。
oauth_home = tuitaへ移動
share_send_chat = チャットで送信
share_download = メディアを保存
share_download_n = メディア{ $number }を保存
share_chat_title = 投稿をチャットで送信
share_chat_sent = { $handle }さんに送信しました
hover_card_label = { $name }さんのプロフィールカード
profile_affiliation_role = ({ $label })
profile_media_filter = メディアの種類
profile_media_all = すべてのメディア
profile_media_photos = 写真
profile_media_videos = 動画
profile_empty_videos_title = まだ動画はありません
profile_empty_videos_body = 動画付きの投稿がここに表示されます。
account_add_existing = 既存のアカウントを追加
rail_label = 検索とおすすめ
rail_search_submit = 検索
rail_show_more = さらに表示
rail_footer = リンク
chat_new = 新しいチャット
chat_search = 会話を検索
chat_search_none = 検索に一致する会話はありません。
chat_start_title = 会話を始める
chat_start_body = リストから会話を選ぶか、新しい会話を始めましょう。
explore_sections = 話題のセクション
explore_see_more = さらに表示
history_title = 履歴
history_tabs = 履歴のセクション
history_likes_label = いいねした投稿
video_play = 再生
video_pause = 一時停止
video_mute = ミュート
video_unmute = ミュート解除
video_volume = 音量
video_seek = シーク
video_position = { $current }／{ $total }
video_speed = 再生速度
video_fullscreen = 全画面表示
video_exit_fullscreen = 全画面表示を終了
video_pip = ピクチャインピクチャ
video_exit_pip = ピクチャインピクチャを終了
video_error = この動画は再生できません。
media_pager = { $index }/{ $count }
lightbox_hide_panel = パネルを隠す
lightbox_show_panel = パネルを表示
lightbox_view_post = 投稿を表示
lightbox_panel = 投稿と返信
emotepick_tabs = 絵文字セット
emotepick_tab_emoji = 絵文字
emotepick_tab_custom = カスタム
admin_emote_tab = エモート
admin_emote_title = カスタムエモート
admin_emote_desc = エモートはインスタンス全体で共有されます。誰でもポスト、名前、メッセージで :shortcode: として使えます。ショートコードは変更できません。エモートを削除して、もう一度アップロードしてください。
admin_emote_shortcode = ショートコード
admin_emote_shortcode_hint = 英数字とアンダースコアで2〜32文字。:shortcode: の形で表示されます。
admin_emote_invalid = 英数字とアンダースコアのみ、2〜32文字で入力してください。
admin_emote_category = カテゴリ
admin_emote_category_hint = 任意。ピッカーでエモートをグループ分けします。
admin_emote_file = エモート画像
admin_emote_file_hint = PNG、JPEG、WebP、GIF（256 KBまで）。ここにファイルをドロップするか、選択してください。
admin_emote_file_type = PNG、JPEG、WebP、GIFの画像ではありません。
admin_emote_file_size = 画像が大きすぎます（最大256 KB）。
admin_emote_choose_file = 画像を選択
admin_emote_change_file = 画像を変更
admin_emote_upload = エモートをアップロード
admin_emote_upload_failed = エモートをアップロードできませんでした。もう一度お試しください。
admin_emote_uploaded = :{ $shortcode }: を追加しました。
admin_emote_list = このインスタンスのエモート
admin_emote_none = カスタムエモートはまだありません。
admin_emote_no_category = カテゴリなし
admin_emote_category_for = :{ $shortcode }: のカテゴリ
admin_emote_saved = カテゴリを保存しました。
admin_emote_delete = :{ $shortcode }: を削除
admin_emote_delete_title = このエモートを削除しますか？
admin_emote_delete_body = :{ $shortcode }: は画像として表示されなくなり、通常のテキストになります。使用したポストのテキストはそのまま残ります。
admin_emote_delete_confirm = エモートを削除
admin_emote_deleted = エモートを削除しました。
admin_act_log_emoji_create = エモートを追加
admin_act_log_emoji_update = エモートを変更
admin_act_log_emoji_delete = エモートを削除
e2ee_settings = 暗号化メッセージ
e2ee_settings_desc = パスフレーズ、この端末、リセット
e2ee_status_label = 状態
e2ee_status_none = オフです。オンにすると、エンドツーエンドで暗号化されたメッセージを送受信できます。
e2ee_status_locked = この端末ではロックされています。ここでメッセージを読むには、パスフレーズを入力してください。
e2ee_status_ready = オンで、この端末ではロック解除済みです。
e2ee_keys_error = 暗号鍵を確認できませんでした。
e2ee_setup_title = 暗号化メッセージをオンにする
e2ee_setup_body = このサーバーのユーザーへのメッセージは、お使いのブラウザで暗号化されます。サーバーには読み取れないテキストだけが保存されます。パスフレーズを使うと、別の端末でもメッセージのロックを解除できます。
e2ee_setup_warning = パスフレーズは復元できません。忘れた場合は暗号化をリセットできますが、以前のメッセージは失われます。
e2ee_setup_submit = オンにする
e2ee_setup_done = 暗号化メッセージをオンにしました
e2ee_unlock_title = 暗号化メッセージのロックを解除
e2ee_unlock_body = この端末で暗号化メッセージを読み書きするには、パスフレーズを入力してください。
e2ee_unlock_submit = ロック解除
e2ee_unlock_wrong = パスフレーズが違います。
e2ee_unlock_done = ロックを解除しました
e2ee_passphrase = パスフレーズ
e2ee_passphrase_confirm = パスフレーズの確認
e2ee_passphrase_hint = 10文字以上で入力してください。
e2ee_passphrase_short = 10文字以上にしてください。
e2ee_passphrase_mismatch = パスフレーズが一致しません。
e2ee_failed = 問題が発生しました。もう一度お試しください。
e2ee_unsupported = このブラウザでは暗号化メッセージを利用できません。
e2ee_forget = この端末から削除
e2ee_forget_hint = お使いのブラウザから、あなたの鍵と信頼済みの連絡先を削除します。パスフレーズでもう一度ロックを解除できます。
e2ee_forget_done = この端末から削除しました
e2ee_reset = 暗号化をリセット
e2ee_reset_hint = 新しい鍵を作成します。以前に送受信したメッセージは読めなくなります。
e2ee_reset_title = 暗号化をリセットしますか？
e2ee_reset_body = 以前のメッセージは、あなたもやり取りした相手も読めなくなり、元に戻せません。連絡先には新しい鍵を信頼するよう求められます。新しいパスフレーズを設定してください。
e2ee_reset_submit = リセット
e2ee_reset_done = 暗号化をリセットしました
e2ee_note_sealed = エンドツーエンド暗号化
e2ee_note_remote = エンドツーエンド暗号化なし：この相手は別のサーバーにいます。
e2ee_note_plain = エンドツーエンド暗号化なし。
e2ee_plain_mark = 暗号化なし
e2ee_preview = 暗号化メッセージ
e2ee_line_sealed = 暗号化メッセージ
e2ee_line_own_key = すでにお持ちでない鍵宛てに送信されました
e2ee_line_peer_key = まだ信頼していない鍵で送信されました
e2ee_line_unreadable = 開けませんでした
e2ee_line_unsupported = このブラウザでは暗号化メッセージを開けません
e2ee_block_peer_off = { $handle }さんはまだ暗号化メッセージをオンにしていません。
e2ee_block_self_off = まず設定で暗号化メッセージをオンにしてください。
e2ee_block_unlock = まず設定で暗号化メッセージのロックを解除してください。
e2ee_block_downgrade = { $handle }さんは以前に暗号化メッセージを使っていました。この会話が暗号化なしのメッセージに戻ることはありません。
e2ee_block_changed = { $handle }さんに書き込むには、新しい鍵を信頼してください。
e2ee_block_error = 暗号鍵を確認できませんでした。
e2ee_changed_title = { $name }さんの暗号鍵が変わりました
e2ee_changed_body = 暗号化をリセットした、新しい端末に移った、あるいは第三者が割り込んでいる可能性があります。信頼する前に、相手と新しい安全番号を照合してください。照合するまで送信できません。
e2ee_changed_old = 信頼していた安全番号
e2ee_changed_new = 新しい安全番号
e2ee_trust = 新しい鍵を信頼
e2ee_safety_open = 安全番号
e2ee_safety_title = 安全番号
e2ee_safety_body = この番号は、このチャットではなく、直接会うか通話で{ $name }さんと照合してください。両方の画面で一致していれば、間に誰もいません。

## 0031
composer_upload_failed = アップロードに失敗しました。もう一度お試しください。
composer_send_failed = tuitaに接続できませんでした。接続を確認して、もう一度お試しください。
composer_open_failed = 投稿画面を開けませんでした。もう一度お試しください。

# Embeds (embed::*)
post_embed = ポストを埋め込む
profile_embed = プロフィールを埋め込む
embed_dialog_title = サイトに埋め込む
embed_dialog_lead = このコードをページのHTMLに貼り付けてください。埋め込みには、ログインしなくても誰でも見られる内容が表示されます。
embed_layout = レイアウト
embed_layout_card = カード
embed_layout_posts = ポスト付き
embed_layout_full = プロフィール全体
embed_preview = プレビュー
embed_code = コード
embed_copy = コードをコピー
embed_copied = 埋め込みコードをコピーしました
embed_copy_failed = コピーできませんでした。コードを選択して手動でコピーしてください。
embed_open_post = { $instance }で見る
embed_open_profile = { $instance }でプロフィールを見る
embed_more_posts = { $instance }でほかのポストを見る
embed_no_posts = 公開ポストはまだありません。
embed_replies =
    { $count ->
       *[other] 返信{ $compact }件
    }
embed_reposts =
    { $count ->
       *[other] リポスト{ $compact }件
    }
embed_likes =
    { $count ->
       *[other] いいね{ $compact }件
    }

## central-auth
profile_new = 新しいプロフィール
profile_new_sub = アカウントにログインしています。このインスタンスでのプロフィールのハンドルと名前を選んでください。
profile_create = プロフィールを作成
settings_central_desc = パスワード、パスキー、ログイン中の端末は、このインスタンスではなくアカウントに属します。
settings_central_link = アカウントを管理
