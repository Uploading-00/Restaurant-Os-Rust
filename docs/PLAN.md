# خطة تنفيذ نسخة Rust الموازية — V1

**المواصفة:** `rust/docs/SPEC.md` — **المهام:** `rust/docs/TODO.md`
**آخر تحديث:** 2026-11-30

---

## 1. المبادئ الحاكمة

- شريحة رأسية كاملة في كل مرة: مخطط/هجرة + منطق + مسار API + اختبار.
- اختبار فاشل قبل كل سلوك جديد (RED → GREEN → REFACTOR).
- لا تعديل على نسخة TypeScript إطلاقاً في هذه المرحلة.
- كل بوابة تُشغَّل فعلياً ويُسجَّل ناتجها، ولا يُكتفى بـ «يبدو سليماً».

## 2. المكوّنات والتبعيات

```
[foundation: workspace/config/error/tracing/db+migrations]
        │
        ├── [domain: money/pricing/permissions/state]  ← اختبارات وحدة نقية
        │            │
        │            ├── [identity: users/sessions/setup/login/guard]
        │            │            │
        │            │            ├── [catalog: categories/items]
        │            │            │            │
        │            │            │            ├── [ordering: create/submit + audit]
        │            │            │            │            │
        │            │            │            │            ├── [kitchen: queue/fire/complete]
        │            │            │            │            │
        │            │            │            │            └── [payment: pay + ledger]
        │            │            │            │
        │            │            │            └── [gates: smoke + docs]
```

## 3. ترتيب التنفيذ

| المرحلة | المكوّن | مخرَج قابل للتحقق |
| --- | --- | --- |
| P0 | foundation | الخادم يستجيب `GET /health` مع حالة DB |
| P1 | identity | `setup` ثم `login` ثم مسار محمي يرفض بدون صلاحية |
| P2 | catalog | إنشاء فئة وصنف وقراءتهما بصلاحية |
| P3 | ordering | إنشاء طلب بحساب سعر من `domain` وإرساله للمطبخ، مع audit |
| P4 | kitchen | طابور المطبخ وانتقالات الحالة |
| P5 | payment | دفع يغلق الطلب ويكتب قيدين متوازنين + audit في معاملة واحدة |
| P6 | gates | كل البوابات خضراء + توثيق النتائج |

## 4. المخاطر وسبل التخفيف

| الخطر | التخفيف |
| --- | --- |
| DNS معطّل في Shell؛ Cargo لا يجلب الحزم | تصدير `HTTPS_PROXY=http://127.0.0.1:8899` في كل أمر، والوكيل المحلي يستخدم DoH. يُوثَّق في السكربتات. |
| اختلاف واجهة `diesel-async` عن المتوقّع | التحقق من docs.rs قبل كتابة الاستدعالات؛ البدء بـ `AsyncStdConnection`/`DeadpoolConnection` حسب التوثيق، والتراجع إلى `diesel_migrations` المتزامن عبر `spawn_blocking` إن لزم. |
| تضارب بيانات الاختبارات | كل حالة تنشئ مخططاً فريداً `test_<uuid>` عبر `SET search_path` وتُسقطه في `Drop`. |
| تعقيد الجلسات | استخدام `actix-session 0.12` بميزة `cookie-session`؛ تخزين `user_id` فقط، والصلاحيات تُقرأ من DB في كل طلب. |
| تضخم M1 | منع أي قدرات خارج المسار العمودي؛ كل ما تبقى في «خارج النطاق» بالمواصفة. |
| حساسية المال | `i64` سنتيم و`checked_add` فقط؛ اختبارات حدّية للفيض والصفر والخصم. |

## 5. ما يمكن تنفيذه بالتوازي

- اختبارات `domain` (نقية) يمكن كتابتها قبل الانتهاء من طبقة DB.
- سكربتات `scripts/` و`docker-compose.yml` مستقلة عن منطق API.
- بقية الأجزاء متسلسلة بسبب التبعية.

## 6. نقاط التحقق بين المراحل

بعد كل مرحلة: `cargo test -p <crate>` + `cargo clippy -p <crate> --all-targets -- -D warnings` + `cargo fmt --all -- --check`.
عند P6: `./scripts/test.sh` ثم `./scripts/smoke.sh`، وتسجيل الناتج الفعلي في `rust/docs/VERIFICATION.md`.

## 7. مصادر تحقَّق منها قبل التنفيذ

- `cargo info` لضبط الإصدارات الفعلية: actix-web 4.20، actix-session 0.12، diesel 2.4، diesel-async 0.10، argon2 0.6، validator 0.21، config 0.15، uuid 1.29.
- docs.rs لـ `diesel-async` (ميزات `postgres`,`deadpool`,`migrations`) و`actix-session` (`cookie-session`) قبل أول استخدام.

## 8. القرارات المعلّقة (لا تحجب M1)

- آلية الاستبدال النهائي للنسخة TypeScript.
- نظام التشغيل المستهدف للإنتاج.
- تفاصيل المراحل 2+ من خريطة القدرات؛ تُفصَّل في مواصفة دلتا بعد M1.
