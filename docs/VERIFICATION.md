# سجل التحقق — نسخة Rust الموازية (M1)

التاريخ: 2026-11-30
البيئة: `rustc 1.100.1`, `cargo 1.100.1`, PostgreSQL 19 عبر `docker compose` على `127.0.0.1:5433`.
المتغيرات المستخدمة: `DATABASE_URL=postgres://ros:ros@127.0.0.1:5433/ros`، ووكيل CONNECT محلي
`HTTPS_PROXY=HTTP_PROXY=http://127.0.0.1:8899` عند الحاجة للشبكة.

## النتائج الفعلية

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| تنسيق | `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` | `FMT_OK` |
| جودة الكود | `cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings` | `Finished dev profile` بلا أخطاء |
| كل الاختبارات | `cargo test --manifest-path rust/Cargo.toml --workspace` | **34 ناجحاً، 0 فاشلاً** |
| اختبار الدخان | `./rust/scripts/smoke.sh` | `SMOKE_OK` |
| إعداد Docker | `docker compose -f rust/docker-compose.yml config --quiet` | `COMPOSE_OK` |

تفصيل الاختبارات: `ros-domain` 22 (money 4، pricing 12، order_state 6)،
واختبارات التكامل 12: health 1، setup 1، login 2، rbac 2، catalog 2، orders 2، kitchen 1، payment 1.

## ما يغطيه الدخان فعلياً

خادم Actix حقيقي على `127.0.0.1:3011` مقابل قاعدة `ros_smoke` المنشأة حديثاً:
`GET /health` ← `POST /setup` ← رفض التكرار 409 ← `POST /auth/login` (كوكي HttpOnly) ←
`POST /catalog/items` ← `POST /orders` (لقطة سعر، المجموع 2500 سنت) ← `POST /orders/{id}/submit` ←
`GET /kitchen/queue` ← `fire` ← `complete` ← `POST /orders/{id}/pay` ← رفض الدفع المكرر 409.

## ملاحظات

- لم يُجرَ أي `git commit` بطلب المستخدم.
- لم تُعدّل أي ملف من نسخة TypeScript؛ كل الإضافات تحت `rust/`.
- تتبّع `audit_log` داخل نفس المعاملة، والقيود الدفترية متوازنة (مدين = دائن = 1750 سنت في اختبار الدفع).
- الضريبة افتراضاً 0% (`tax_rate_bps = 0`) وقابلة للضبط في جدول `restaurants`.

---

# سجل التحقق — الواجهة الموازية V1 (جارٍ)

التاريخ: 2026-11-30
البيئة: `rustc 1.100.1`، PostgreSQL 19.0 ثنائيات مستقلة على `127.0.0.1:5433` (بلا docker)،
`node v24.22.3` / `npm 11.19.1`.

## V1 — P1.3 و P1.4 (هذه الجلسة)

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| تنسيق | `cargo fmt --all -- --check` | نظيف |
| جودة الكود | `cargo clippy --workspace --all-targets -- -D warnings` | نظيف بعد إصلاح `too_many_arguments` في `update_user` (بنية `UpdateUser` جديدة) |
| كل اختبارات Rust | `cargo test --workspace` | **36 ناجحاً، 0 فاشل** (منها `users.rs` — P1.3) |
| اختبارات الويب | `npm --prefix web test` | **28 ناجحاً، 0 فاشل** (منها 23 جديدة لـ P1.4) |
| فحص الأنواع | `npm --prefix web run typecheck` | نظيف بعد تخفيض `lib` من `es2025` إلى `es2024` (غير مدعوم في TS 5.9) |
| بناء الويب | `npm --prefix web run build` | نجح (`dist/` ~486KB) |
| دخان حقيقي موسّع | خادم فعلي على `127.0.0.1:3011` مقابل `ros_smoke` | `SMOKE_OK` |

تفصيل دخان V1: `GET /health` و `/api/v1/health` ← `POST /api/v1/setup` (snake_case) ← رفض التكرار 409 ←
`POST /api/v1/auth/pin` (كوكي HttpOnly، مغلف camelCase) ← `GET /api/v1/auth/me` ← رفض PIN 401 ←
`POST /auth/logout` ثم `me` يرفض 401 ← إعادة دخول ← `GET /api/v1/roles` (owner) ← `GET /api/v1/users` بلا جلسة يرفض 401.

ملفات P1.4 الجديدة: `web/src/features/auth/{schemas,session}.ts` (+اختباراتها)،
`web/src/surfaces/{setup,login}/{SetupScreen,LoginScreen}.tsx` (+اختباراتها)، `web/src/app/i18n.ts` (ar/fr + RTL)؛
المسارات في `web/src/app/router.tsx` أصبحت تعرض الشاشتين الفعليتين.

إصلاحات ضرورية لتشغيل الويب مستقلاً عن المونوريبو (النسخة المرفوعة تفتقد `packages/`):
حذف تبعيتَي `file:../../packages/*` من `web/package.json` (غير مستخدمتين في الكود حتى الآن؛
aliases في `vite.config.ts` تبقى بلا ضرر)، وإضافة `@testing-library/user-event` كأداة اختبار.

ملاحظة تشغيلية: `scripts/smoke.sh` الأصلي يتطلب docker؛ في بيئات بلا docker يمكن تكرار تسلسل الدخان أعلاه يدوياً
بأي خادم PostgreSQL على `127.0.0.1:5433`.

## V1 — P2.1 (هذه الجلسة، تتمة 2026-11-30)

| التحقق | الأمر | الناتج |
| --- | --- | --- |
| اختبارات catalog_core الجديدة | `cargo test -p ros-tests --test catalog_core` | **4/4 أخضر** (RED أولاً ثم GREEN) |
| كل الاختبارات | `cargo test --workspace` | **40 ناجحاً، 0 فاشل** (36 سابقة + 4 جديدة) |
| جودة الكود | `cargo clippy --workspace --all-targets -- -D warnings` | نظيف (بعد إصلاح collapsible_if) |
| التنسيق | `cargo fmt --all -- --check` | نظيف |

مفاتيح P2.1:

- هجرة `0010_catalog_full`: أعمدة ثنائية اللغة (`name_ar/name_fr`)، `position`، `archived`، `available`،
  `tax_rate_bps` (0..10000 مع CHECK)، `station_id`، جدول `stations`، فهارس جزئية للمقارئ غير المؤرشفة. ترقيم 0010 لأن 0008/0009 مشغولان.
- واجهة كاملة: CRUD للفئات/الأصناف/المحطات مع GET مفرد، أرشفة ناعمة عبر DELETE، `?include_archived=true`،
  قبول snake_case (M1) و camelCase (TS) على المدخلات عبر serde aliases.
- RBAC: القراءة `catalog.read`؛ الكتابة `catalog.write`؛ و`PATCH /catalog/items/{id}` يقبل
  `availability.write` لتعديل `available` فقط (حارس `CatalogItemPatch` الجديد) — مطابق لأدوار cashier الم seeded.
- إصلاح جذري خارج نطاق المهمة لكنه ضروري: `login_handler` كان يطابق PIN ضد "أول مستخدم" فقط
  (`find_login_user` بـ `.first`) — أصبح يطابق ضد كل المستخدمين النشطين (`find_active_login_users`)
  مع الحفاظ على قفل المحاولات الفاشلة. اختبارات M1 للقفل والدخول ما تزال خضراء.
- كل الكتابات تسجل audit داخل نفس المعاملة؛ كل الاستعلامات مقيدة بـ tenant_id + branch_id.
