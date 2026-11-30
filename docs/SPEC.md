# المواصفة — نسخة Rust الموازية — V1

**الحالة:** مسودة للاعتماد (2026-11-30)
**القرارات المُدخلة:** نسخة موازية من الصفر، تصميم حر، Actix-web + Diesel، الخادم أولاً، والواجهة React/Electron تبقى على النسخة الحالية حتى إشعار لاحق.
**لا تُنقض هذه المواصفة** `tasks/spec.md` الخاص بنسخة TypeScript؛ ذلك مستند منفصل لنظام ساري.

---

## 1. الهدف

بناء خادم API جديد بلغة Rust داخل المستودع نفسه، يعمل جنباً إلى جنب مع الخادم الحالي دون تعديل سلوكه، تمهيداً لاستبداله لاحقاً.

- **المستخدم النهائي:** نفس مطعم الفرع الواحد (كاشير، نادل، مطبخ، إدارة).
- **القيمة:** أساس مترجم ومُختبر بعقد جديد حر، يسمح بنقل المجالات واحداً تلو الآخر دون توقف النظام الحالي.
- **تعريف النجاح للمرحلة الأولى (M1):** مسار عمودي واحد يعمل فعلياً من الإعداد إلى الدفع، مع اختبارات تكامل على PostgreSQL حقيقي، وكل بوابات الجودة تمرّ.

### خريطة القدرات (Capability Map)

| المعرّف | المسؤولية | يعتمد على |
| --- | --- | --- |
| `foundation` | Cargo workspace، إعدادات، تسجيل، أخطاء، اتصال DB والهجرات | — |
| `identity` | المستخدمون، PIN/كلمة المرور، الجلسات، مصفوفة الصلاحيات | `foundation` |
| `catalog` | الفئات والأصناف والخيارات والأسعار | `identity` |
| `ordering` | الطلبات، السلة، التسعير، لقطات السعر، الإلغاء/الاسترجاع | `catalog`, `identity` |
| `kitchen` | طابور المطبخ، المحطات، الإسقاط والاسترجاع | `ordering` |
| `payment` | الدفع، الورديات، تقرير Z، السجل المحاسبي | `ordering`, `identity` |
| `printing` | ESC/POS وطابور الطباعة | `ordering` |
| `inventory` | المواد والوصفات والحركات والمشتريات | `catalog`, `payment` |
| `accounting` | دفتر الأستاذ والفترات والإقفال والقوائم | `payment`, `inventory` |
| `people` | الموظفون والحضور والعملاء والتوصيل | `identity` |
| `reporting` | المؤشرات والتقارير والتصدير | `accounting`, `ordering` |
| `realtime` | WebSocket لتنبيهات الحالة والتحديثات | `ordering`, `kitchen` |

**ترتيب البناء:** `foundation` ← `identity` ← `catalog` ← `ordering` ← `kitchen` ← `payment`. بقية القدرات تُفصّل في مراحل لاحقة بعد اعتماد M1.

---

## 2. التقنيات

| البند | الاختيار | السبب |
| --- | --- | --- |
| اللغة | Rust stable (المثبّت: 1.100.1) | طلب المستخدم |
| إطار الويب | Actix-web 4.20 | طلب المستخدم |
| ORM | Diesel 2.4 + diesel-async 0.10 (ميزات `postgres`,`deadpool`,`migrations`) | طلب المستخدم، مع دعم Tokio الخاص بـ Actix |
| قاعدة البيانات | PostgreSQL 19 (حاوية Docker محلية للتطوير والاختبار) | قرار B2 في المواصفة الأصلية |
| التصديق | argon2 لتجزئة PIN/كلمة المرور + جلسة كوكي HttpOnly مقابل جدول `sessions` | بلا اعتماد على مكتبة جلسات ثقيلة |
| الصلاحيات | مفاتيح صلاحية نصية في DB، رفض افتراضي على كل مسار | قرار B7 |
| التحقق من المدخلات | `serde` صارم + `validator` على كل DTO خارجي | لأن قاعدة «كل مدخل يُفحص» |
| المال | `i64` بالسنتيم، بلا فاصلة عائمة | قاعدة المال |
| الكميات (لاحقاً) | `BigDecimal` أو `NUMERIC` في SQL، لا `i64` | قرار B6 |
| الأخطاء | `thiserror` للأخطاء النطقية + `ApiError` يُحوَّل إلى استجابة HTTP | توحيد الشكل |
| السجل | `tracing` + `tracing-subscriber` | بنية قياسية |
| الاختبار | `cargo test`؛ تكامل مع PostgreSQL حقيقي بمخطط اختبار معزول لكل حالة | بوابة M1 |
| التنسيق/الفحص | `cargo fmt --all -- --check`، `cargo clippy --workspace --all-targets -- -D warnings` | بوابة M1 |

> **ملاحظة بيئة هذا الجهاز:** DNS معطّل في Shell. سلسلة الأدوات ثُبّتت عبر وكيل CONNECT محلي على `http://127.0.0.1:8899` يستخدم DNS-over-HTTPS. أوامر Cargo في هذه الجلسة تحتاج تصدير `HTTPS_PROXY`/`HTTP_PROXY` إلى هذا العنوان. على جهاز طبيعي لا حاجة لذلك.

---

## 3. الأوامر

من جذر المستودع (كل الأوامر داخل `rust/`):

```bash
cd rust
cargo build --workspace
cargo run -p ros-server
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
./scripts/dev.sh          # يشغّل PostgreSQL ثم الخادم
./scripts/test.sh         # يشغّل PostgreSQL ثم كل الاختبارات
./scripts/smoke.sh        # يطلب /health وينفّذ مسار M1 عبر curl
```

قاعدة البيانات المحلية:

```bash
docker compose -f rust/docker-compose.yml up -d postgres
export DATABASE_URL=postgres://ros:ros@127.0.0.1:5433/ros
```

المنفذ 5433 لتجنّب التصادم مع خدمة نسخة TypeScript على 5432.

---

## 4. بنية المشروع

```
rust/
├── Cargo.toml                  # Cargo workspace
├── Cargo.lock
├── rust-toolchain.toml         # تثبيت إصدار متسق
├── docker-compose.yml          # PostgreSQL للنسخة Rust فقط
├── crates/
│   ├── domain/                 # منطق نقي: money, pricing, permissions, order state
│   ├── db/                     # Diesel schema/models/repositories + migrations/
│   ├── api/                    # Actix app, DTOs, handlers, auth, middleware
│   └── escpos/                 # (مؤجل) مستحقات الطباعة
├── apps/
│   └── server/                 # binary: ros-server
├── tests/                      # اختبارات تكامل على PostgreSQL
├── scripts/                    # dev.sh, test.sh, smoke.sh
├── docs/
│   ├── SPEC.md                 # هذا الملف
│   ├── PLAN.md                 # خطة التنفيذ (بعد الاعتماد)
│   └── TODO.md                 # المهام القابلة للتنفيذ (بعد الاعتماد)
└── target/                     # مستبعد من Git
```

قواعد بنية:

- `domain` لا يعتمد على Actix ولا Diesel — اختباراته وحدة نقية سريعة.
- `db` هو الوحيد الذي يعرف SQL وDiesel؛ `api` يستدعيه عبر repositories.
- `api` لا يحتوي حساباً مالياً؛ يستدعي `domain`.
- لا استيراد لأي حزمة من نسخة TypeScript.

---

## 5. أسلوب الكود

```rust
//Money is always integer cents. Never use f64 for amounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money(i64);

impl Money {
    pub const ZERO: Self = Self(0);

    pub fn from_cents(cents: i64) -> Self {
        Self(cents)
    }

    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    pub fn cents(self) -> i64 {
        self.0
    }
}
```

الاصطلاحات:

- أسماء الأنواع/الدوال `PascalCase`/`snake_case`، الثوابت `SCREAMING_SNAKE_CASE`.
- تعليقات الشيفرة بالإنجليزية، والمستندات بالعربية.
- كل خطأ نطقي نوع صريح في `domain`، يُترجم في `api` إلى `ApiError`.
- لا `unwrap()` في مسار طلب؛ `expect()` مسموح في اختبارات فقط.
- `serde` يرفض الحقول غير المعروفة على DTOs (`deny_unknown_fields`).
- كل معامل مالي داخل معاملة DB واحدة تكتب سطر `audit_log` في نفس المعاملة.

---

## 6. استراتيجية الاختبار

| المستوى | المكان | ما يُختبر |
| --- | --- | --- |
| وحدة | `crates/domain/src/**` | المال والتسعير والصلاحيات وانتقالات حالة الطلب |
| تكامل | `tests/` | المسارات + قاعدة 데이터 حقيقية بمخطط معزول لكل حالة |
| عقد داخلي | `tests/api.rs` | شكل JSON ورموز HTTP ورفض الافتراضي للصلاحية |
| دخان | `scripts/smoke.sh` | خادم فعلي + `curl` على المسارات الأساسية |

قواعد:

- كل حالة اختبار تستخدم `search_path` لمخطط فريد (`test_<uuid>`) وتُسقطه في النهاية.
- لا اختبارات تعتمد على ترتيب التنفيذ أو حالة قاعدة مشتركة.
- هدف تغطية `domain` ≥ 90% في M1؛ لا عتبة إجبارية بعد على بقية الحزم.
- بوابة M1: `cargo test --workspace` + `clippy` + `fmt` + `smoke` كلها خضراء.

---

## 7. الحدود

- **دائماً:** إبقاء نسخة TypeScript كما هي؛ كتابة اختبار فاشل قبل كل سلوك جديد؛ تنفيذ شرائح رأسية صغيرة؛ توثيق النتائج الفعلية للأوامر.
- **اسأل أولاً:** أي تعديل على `package.json` أو مسارات الواجهة أو مخطط نسخة TypeScript؛ إضافة حزمة خارجية ثقيلة؛ تغيير شكل API بعد اعتماده؛ أي عملية على قاعدة بيانات غير محلية.
- **أبداً:** حذف أو تعديل ملفات نسخة TypeScript؛ استخدام F64 للمال؛ السماح بمسار بلا فحص صلاحية؛ تعديل سجل `audit_log`؛ ربط الواجهة بالنسخة الجديدة قبل مرحلة منفصلة.

---

## 8. معايير نجاح M1 (قابلة للتحقق)

1. `cargo build --workspace` و`cargo test --workspace` و`cargo clippy --workspace --all-targets -- -D warnings` و`cargo fmt --all -- --check` تمرّ.
2. `GET /health` يُجيب 200 مع حالة قاعدة البيانات.
3. `POST /setup` ينشئ أول مستخدم وإعدادات المطعم مرة واحدة فقط.
4. `POST /auth/login` بـ PIN يصدر كوكي جلسة HttpOnly، وكل مسار لاحق يرفض بدون صلاحية صريحة (رفض افتراضي).
5. `GET/POST /catalog/categories` و`/catalog/items` تعمل بصلاحياتها.
6. `POST /orders` يحسب السعر من `domain` ويخزّن لقطة سعر، ثم `POST /orders/{id}/submit` يُدخل الطلب طابور المطبخ.
7. `GET /kitchen/queue` و`POST /kitchen/{id}/fire` و`/complete` تعمل.
8. `POST /orders/{id}/pay` يغلق الطلب ويكتب سطر audit وقيوداً متوازنة داخل نفس المعاملة.
9. `scripts/smoke.sh` ينفّذ المسار كاملاً على خادم فعلي ويفشل بأي انحراف.

---

## 9. خارج النطاق (مؤجل صراحة)

- إعادة كتابة واجهة React أو سطح مكتب Electron؛ أي WASM.
- محاكاة مسارات/استجابات نسخة TypeScript أو إعادة استخدام هجراتها.
- السحابة والمزامنة وPGlite.
- المخزون والمحاسبة الكاملة والموظفون والتوصيل والتقارير والطباعة والWebSocket (كلها في خريطة القدرات، لكن بعد M1).
- النسخ الاحتياطي/النشر الإنتاجي وآلية الاستبدال النهائي للنسخة القديمة.

---

## 10. القرارات المحسومة والأسئلة المتبقية

**محسوم (بقرار المالك 2026-11-30):**

1. **العملة والضرائب:** MAD، ونسبة الضريبة تبدأ بـ 0% وتكون قابلة للضبط من إعدادات المطعم. لا تُثبَّت نسبة في الكود.

**افتراضات مقبولة ضمنياً ما لم يُعترض عليها قبل الخطة:**

2. **بقاء `tenant_id`/`branch_id`:** نُبقيهما في المخطط الجديد تحسّباً للتوسع.
3. **سياسة PIN:** 4–8 أرقام، 5 محاولات فاشلة ثم قفل 15 دقيقة.
4. **آلية الاستبدال النهائي:** تُحسم في مرحلة منفصلة؛ لا تؤثر على M1.
5. **نظام التشغيل المستهدف للإنتاج:** يُحسم عند النشر؛ لا يؤثر على كود M1.
