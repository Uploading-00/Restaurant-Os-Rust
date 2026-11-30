# استعداد رفع المشروع إلى GitHub

## قبل الرفع

- أنشئ المستودع البعيد على GitHub.
- سمّ الفرع الافتراضي `main`.
- استخدم مستودعاً خاصاً حتى اكتمال بقية مراحل التطوير إن كان المشروع تجارياً.
- أدرج مفتاحاً واحداً على الأقل للمشرف ضمن إعدادات المستودع.
- فعّل:
  - Require a pull request before merging
  - Require status checks for `rust` و`web`
  - Require branches to be up to date
  - Dependency graph وDependabot alerts
  - Secret scanning وPush protection إن كان متاحاً

## ربط المستودع

```bash
git remote add origin <SSH_OR_HTTPS_URL>
git branch -M main
git push -u origin main
```

لا ترفع ملفات `.env` أو مفاتيح جلسات حقيقية. ملف `.env.example` آمن ويعرض أسماء المتغيرات فقط.

## المسائل المقترحة للمرحلة المقبلة

أنشئ هذه المسائل بعد رفع المستودع، مرتبة حسب الخطة:

1. `P4.1 — تنفيذ واجهات KDS/Board`
2. `P4.2 — أحداث SSE واتصالات الواجهة`
3. `P4.3 — شاشات KDS وBoard`
4. `P5.1 — إعدادات الفروع والأسعار والطابعات`
5. `P5.2 — ورديات النقد والدرج وتقارير X`
6. `P5.3 — طابور الطباعة وحالات الطباعة`
7. `P5.4 — شاشة الإعدادات وحوار الوردية`
8. P6: الصالة والتقارير والمستخدمون والتصدير
9. P7: Electron وPlaywright وsmoke-full والتحقق النهائي

كل Issue يجب أن يتضمن Acceptance Criteria ومرتبطاً بالمرحلة في `docs/WEB_TODO.md`.
