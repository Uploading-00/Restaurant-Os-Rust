import { FormEvent, useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import {
  archiveCategory,
  archiveItem,
  archiveStation,
  createCategory,
  createItem,
  createModifierGroup,
  createCombo,
  createStation,
  listCategories,
  listItems,
  listModifierGroups,
  listCombos,
  listStations,
  setItemAvailability,
  updateItem,
} from '../../features/catalog/api';
import {
  bpsToTaxPercent,
  categoryFormSchema,
  formatPriceCents,
  itemFormSchema,
  modifierGroupFormSchema,
  comboFormSchema,
  stationFormSchema,
  type Category,
  type Combo,
  type Item,
  type ModifierGroup,
  type Station,
} from '../../features/catalog/schemas';
import { applyHtmlDirection, i18n } from '../../app/i18n';

type CatalogTab = 'categories' | 'stations' | 'items' | 'modifiers' | 'combos';

const TABS: CatalogTab[] = ['categories', 'stations', 'items', 'modifiers', 'combos'];

const TAB_LABEL: Record<CatalogTab, string> = {
  categories: 'catalog.tabCategories',
  stations: 'catalog.tabStations',
  items: 'catalog.tabItems',
  modifiers: 'catalog.tabModifiers',
  combos: 'catalog.tabCombos',
};

export function CatalogScreen() {
  const { t } = useTranslation();
  const [tab, setTab] = useState<CatalogTab>('categories');
  const [categories, setCategories] = useState<Category[]>([]);
  const [stations, setStations] = useState<Station[]>([]);
  const [items, setItems] = useState<Item[]>([]);
  const [modifierGroups, setModifierGroups] = useState<ModifierGroup[]>([]);
  const [combos, setCombos] = useState<Combo[]>([]);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState(false);
  const [alert, setAlert] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  // Create-form field state, one set per tab.
  const [categoryName, setCategoryName] = useState('');
  const [categoryPosition, setCategoryPosition] = useState('0');
  const [stationName, setStationName] = useState('');
  const [itemName, setItemName] = useState('');
  const [itemPriceCents, setItemPriceCents] = useState('0');
  const [itemTaxPct, setItemTaxPct] = useState('0');
  const [itemCategoryId, setItemCategoryId] = useState('');
  const [itemStationId, setItemStationId] = useState('');
  const [itemAvailable, setItemAvailable] = useState(true);
  const [editingItemId, setEditingItemId] = useState<string | null>(null);
  const [editItemName, setEditItemName] = useState('');
  const [editItemNameAr, setEditItemNameAr] = useState('');
  const [editItemNameFr, setEditItemNameFr] = useState('');
  const [editItemPriceCents, setEditItemPriceCents] = useState('0');
  const [editItemTaxPct, setEditItemTaxPct] = useState('0');
  const [editItemCategoryId, setEditItemCategoryId] = useState('');
  const [editItemStationId, setEditItemStationId] = useState('');
  const [editItemAvailable, setEditItemAvailable] = useState(true);
  const [modifierName, setModifierName] = useState('');
  const [modifierMin, setModifierMin] = useState('0');
  const [modifierMax, setModifierMax] = useState('');
  const [modifierPosition, setModifierPosition] = useState('0');
  const [comboName, setComboName] = useState('');
  const [comboPriceCents, setComboPriceCents] = useState('0');
  const [comboTaxPct, setComboTaxPct] = useState('0');
  const [comboItemId, setComboItemId] = useState('');
  const [comboQuantity, setComboQuantity] = useState('1');

  useEffect(() => {
    applyHtmlDirection(i18n.language);
  }, [i18n.language]);

  const reload = useCallback(async () => {
    setLoading(true);
    setLoadError(false);
    try {
      const [categoryRows, stationRows, itemRows, modifierRows, comboRows] = await Promise.all([
        listCategories(),
        listStations(),
        listItems(),
        listModifierGroups(),
        listCombos(),
      ]);
      setCategories(categoryRows);
      setStations(stationRows);
      setItems(itemRows);
      setComboItemId((current) => current || itemRows[0]?.id || '');
      setModifierGroups(modifierRows);
      setCombos(comboRows);
    } catch {
      setLoadError(true);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  async function run(action: () => Promise<void>) {
    setAlert(null);
    setBusy(true);
    try {
      await action();
    } catch (error) {
      setAlert(error instanceof Error ? error.message : t('errors.generic'));
    } finally {
      setBusy(false);
    }
  }

  function submitCategory(event: FormEvent) {
    event.preventDefault();
    const parsed = categoryFormSchema.safeParse({
      name: categoryName,
      position: Number(categoryPosition || 0),
    });
    if (!parsed.success) {
      setAlert(t('errors.invalidForm'));
      return;
    }
    void run(async () => {
      const row = await createCategory(parsed.data);
      setCategories((rows) => [...rows, row]);
      setCategoryName('');
      setCategoryPosition('0');
    });
  }

  function submitStation(event: FormEvent) {
    event.preventDefault();
    const parsed = stationFormSchema.safeParse({ name: stationName });
    if (!parsed.success) {
      setAlert(t('errors.invalidForm'));
      return;
    }
    void run(async () => {
      const row = await createStation(parsed.data);
      setStations((rows) => [...rows, row]);
      setStationName('');
    });
  }

  function submitItem(event: FormEvent) {
    event.preventDefault();
    const parsed = itemFormSchema.safeParse({
      name: itemName,
      priceCents: Number(itemPriceCents || 0),
      taxRatePct: Number(itemTaxPct || 0),
      categoryId: itemCategoryId,
      stationId: itemStationId,
      available: itemAvailable,
    });
    if (!parsed.success) {
      setAlert(t('errors.invalidForm'));
      return;
    }
    void run(async () => {
      const row = await createItem(parsed.data);
      setItems((rows) => [...rows, row]);
      setItemName('');
      setItemPriceCents('0');
      setItemTaxPct('0');
      setItemAvailable(true);
    });
  }

  function submitModifierGroup(event: FormEvent) {
    event.preventDefault();
    const parsed = modifierGroupFormSchema.safeParse({
      name: modifierName,
      minSelect: Number(modifierMin || 0),
      maxSelect: modifierMax ? Number(modifierMax) : undefined,
      position: Number(modifierPosition || 0),
    });
    if (!parsed.success) {
      setAlert(t('errors.invalidForm'));
      return;
    }
    void run(async () => {
      const row = await createModifierGroup(parsed.data);
      setModifierGroups((rows) => [...rows, row]);
      setModifierName('');
      setModifierMin('0');
      setModifierMax('');
      setModifierPosition('0');
    });
  }

  function submitCombo(event: FormEvent) {
    event.preventDefault();
    const parsed = comboFormSchema.safeParse({
      name: comboName,
      priceCents: Number(comboPriceCents || 0),
      taxRatePct: Number(comboTaxPct || 0),
      available: true,
      itemId: comboItemId,
      quantity: Number(comboQuantity || 1),
    });
    if (!parsed.success) {
      setAlert(t('errors.invalidForm'));
      return;
    }
    void run(async () => {
      const row = await createCombo(parsed.data);
      setCombos((rows) => [...rows, row]);
      setComboName('');
      setComboPriceCents('0');
      setComboTaxPct('0');
      setComboItemId('');
      setComboQuantity('1');
    });
  }

  function archiveCategoryRow(id: string) {
    void run(async () => {
      await archiveCategory(id);
      setCategories((rows) => rows.filter((row) => row.id !== id));
    });
  }

  function archiveStationRow(id: string) {
    void run(async () => {
      await archiveStation(id);
      setStations((rows) => rows.filter((row) => row.id !== id));
    });
  }

  function archiveItemRow(id: string) {
    void run(async () => {
      await archiveItem(id);
      setItems((rows) => rows.filter((row) => row.id !== id));
    });
  }

  function toggleAvailability(row: Item) {
    void run(async () => {
      const updated = await setItemAvailability(row.id, !row.available);
      setItems((rows) => rows.map((item) => (item.id === updated.id ? updated : item)));
    });
  }

  function startEditingItem(row: Item) {
    setEditingItemId(row.id);
    setEditItemName(row.name);
    setEditItemNameAr(row.name_ar ?? '');
    setEditItemNameFr(row.name_fr ?? '');
    setEditItemPriceCents(String(row.price_cents));
    setEditItemTaxPct(String(bpsToTaxPercent(row.tax_rate_bps)));
    setEditItemCategoryId(row.category_id ?? '');
    setEditItemStationId(row.station_id ?? '');
    setEditItemAvailable(row.available);
  }

  function cancelEditingItem() {
    setEditingItemId(null);
  }

  function submitItemEdit(event: FormEvent, row: Item) {
    event.preventDefault();
    const parsed = itemFormSchema.safeParse({
      name: editItemName,
      nameAr: editItemNameAr,
      nameFr: editItemNameFr,
      priceCents: Number(editItemPriceCents || 0),
      taxRatePct: Number(editItemTaxPct || 0),
      categoryId: editItemCategoryId,
      stationId: editItemStationId,
      available: editItemAvailable,
    });
    if (!parsed.success) {
      setAlert(t('errors.invalidForm'));
      return;
    }
    void run(async () => {
      const updated = await updateItem(row.id, parsed.data);
      setItems((rows) => rows.map((item) => (item.id === updated.id ? updated : item)));
      setEditingItemId(null);
    });
  }

  const inputClass = 'rounded border p-2 text-sm';
  const buttonClass =
    'rounded bg-blue-600 p-2 font-semibold text-white disabled:opacity-50 disabled:cursor-not-allowed';

  return (
    <main className="mx-auto flex min-h-screen max-w-3xl flex-col gap-6 p-6">
      <header className="flex flex-col gap-1">
        <h1 className="text-2xl font-bold">{t('admin.title')}</h1>
        <p className="text-sm opacity-70">{t('admin.subtitle')}</p>
      </header>

      <div className="flex gap-2" role="tablist" aria-label={t('catalog.title')}>
        {TABS.map((value) => (
          <button
            key={value}
            type="button"
            role="tab"
            aria-selected={tab === value}
            className={`rounded border px-3 py-1 text-sm font-semibold ${
              tab === value ? 'bg-blue-600 text-white' : 'bg-white'
            }`}
            onClick={() => setTab(value)}
          >
            {t(TAB_LABEL[value])}
          </button>
        ))}
      </div>

      {alert ? (
        <p role="alert" className="rounded border border-red-400 bg-red-50 p-2 text-sm text-red-700">
          {alert}
        </p>
      ) : null}

      {loadError ? (
        <div className="flex items-center gap-3">
          <p role="alert" className="text-sm text-red-700">
            {t('catalog.loadError')}
          </p>
          <button type="button" className="rounded border p-2 text-sm" onClick={() => void reload()}>
            {t('catalog.reload')}
          </button>
        </div>
      ) : null}

      {loading && !loadError ? <p className="text-sm opacity-70">{t('common.working')}</p> : null}

      {tab === 'categories' ? (
        <section className="flex flex-col gap-4" aria-label={t('catalog.tabCategories')}>
          <form className="flex flex-wrap items-end gap-3" onSubmit={submitCategory}>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.name')}</span>
              <input
                className={inputClass}
                value={categoryName}
                onChange={(event) => setCategoryName(event.target.value)}
                aria-label={t('catalog.name')}
                maxLength={120}
                required
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.position')}</span>
              <input
                className={inputClass}
                type="number"
                min={0}
                step={1}
                value={categoryPosition}
                onChange={(event) => setCategoryPosition(event.target.value)}
                aria-label={t('catalog.position')}
              />
            </label>
            <button
              type="submit"
              className={buttonClass}
              disabled={busy}
            >
              {t('catalog.addCategory')}
            </button>
          </form>

          {categories.length === 0 && !loading ? (
            <p className="text-sm opacity-70">{t('catalog.empty')}</p>
          ) : (
            <ul className="flex flex-col gap-2">
              {categories.map((row) => (
                <li
                  key={row.id}
                  className="flex items-center justify-between gap-3 rounded border p-2 text-sm"
                >
                  <span className="flex items-center gap-2">
                    <span className="font-semibold">{row.name}</span>
                    {row.name_ar ? <span className="opacity-70">{row.name_ar}</span> : null}
                  </span>
                  <span className="flex items-center gap-2">
                    <span className="opacity-70">{row.position}</span>
                    <button
                      type="button"
                      className="rounded border border-red-400 px-2 py-1 text-red-700"
                      aria-label={`${t('catalog.archive')} ${row.name}`}
                      disabled={busy}
                      onClick={() => archiveCategoryRow(row.id)}
                    >
                      {t('catalog.archive')}
                    </button>
                  </span>
                </li>
              ))}
            </ul>
          )}
        </section>
      ) : null}

      {tab === 'modifiers' ? (
        <section className="flex flex-col gap-4" aria-label={t('catalog.tabModifiers')}>
          <form className="flex flex-wrap items-end gap-3" onSubmit={submitModifierGroup}>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.modifierName')}</span>
              <input
                className={inputClass}
                value={modifierName}
                onChange={(event) => setModifierName(event.target.value)}
                aria-label="اسم مجموعة الإضافة"
                maxLength={120}
                required
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.modifierMin')}</span>
              <input
                className={inputClass}
                type="number"
                min={0}
                step={1}
                value={modifierMin}
                onChange={(event) => setModifierMin(event.target.value)}
                aria-label="الحد الأدنى للاختيار"
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.modifierMax')}</span>
              <input
                className={inputClass}
                type="number"
                min={1}
                step={1}
                value={modifierMax}
                onChange={(event) => setModifierMax(event.target.value)}
                aria-label="الحد الأعلى للاختيار"
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.position')}</span>
              <input
                className={inputClass}
                type="number"
                min={0}
                step={1}
                value={modifierPosition}
                onChange={(event) => setModifierPosition(event.target.value)}
              />
            </label>
            <button
              type="submit"
              className={buttonClass}
              disabled={busy}
            >
              إضافة مجموعة إضافات
            </button>
          </form>

          {modifierGroups.length === 0 && !loading ? (
            <p className="text-sm opacity-70">{t('catalog.empty')}</p>
          ) : (
            <ul className="flex flex-col gap-2">
              {modifierGroups.map((row) => (
                <li
                  key={row.id}
                  className="flex items-center justify-between gap-3 rounded border p-2 text-sm"
                >
                  <span className="flex items-center gap-2">
                    <span className="font-semibold">{row.name}</span>
                    {row.name_ar ? <span className="opacity-70">{row.name_ar}</span> : null}
                  </span>
                  <span className="opacity-70">
                    {row.min_select}–{row.max_select ?? '∞'}
                  </span>
                </li>
              ))}
            </ul>
          )}
        </section>
      ) : null}

      {tab === 'stations' ? (
        <section className="flex flex-col gap-4" aria-label={t('catalog.tabStations')}>
          <form className="flex flex-wrap items-end gap-3" onSubmit={submitStation}>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.name')}</span>
              <input
                className={inputClass}
                value={stationName}
                onChange={(event) => setStationName(event.target.value)}
                aria-label={t('catalog.name')}
                maxLength={120}
                required
              />
            </label>
            <button
              type="submit"
              className={buttonClass}
              disabled={busy}
            >
              {t('catalog.addStation')}
            </button>
          </form>

          {stations.length === 0 && !loading ? (
            <p className="text-sm opacity-70">{t('catalog.empty')}</p>
          ) : (
            <ul className="flex flex-col gap-2">
              {stations.map((row) => (
                <li
                  key={row.id}
                  className="flex items-center justify-between gap-3 rounded border p-2 text-sm"
                >
                  <span className="flex items-center gap-2">
                    <span className="font-semibold">{row.name}</span>
                    {row.name_ar ? <span className="opacity-70">{row.name_ar}</span> : null}
                  </span>
                  <button
                    type="button"
                    className="rounded border border-red-400 px-2 py-1 text-red-700"
                    aria-label={`${t('catalog.archive')} ${row.name}`}
                    disabled={busy}
                    onClick={() => archiveStationRow(row.id)}
                  >
                    {t('catalog.archive')}
                  </button>
                </li>
              ))}
            </ul>
          )}
        </section>
      ) : null}

      {tab === 'items' ? (
        <section className="flex flex-col gap-4" aria-label={t('catalog.tabItems')}>
          <form className="flex flex-wrap items-end gap-3" onSubmit={submitItem}>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.name')}</span>
              <input
                className={inputClass}
                value={itemName}
                onChange={(event) => setItemName(event.target.value)}
                aria-label={t('catalog.name')}
                maxLength={120}
                required
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.priceCents')}</span>
              <input
                className={inputClass}
                type="number"
                min={0}
                step={1}
                value={itemPriceCents}
                onChange={(event) => setItemPriceCents(event.target.value)}
                aria-label={t('catalog.priceCents')}
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.taxPct')}</span>
              <input
                className={inputClass}
                type="number"
                min={0}
                max={100}
                step="0.01"
                value={itemTaxPct}
                onChange={(event) => setItemTaxPct(event.target.value)}
                aria-label={t('catalog.taxPct')}
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.category')}</span>
              <select
                className={inputClass}
                value={itemCategoryId}
                onChange={(event) => setItemCategoryId(event.target.value)}
                aria-label={t('catalog.category')}
              >
                <option value="">{t('catalog.noCategory')}</option>
                {categories.map((row) => (
                  <option key={row.id} value={row.id}>
                    {row.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.station')}</span>
              <select
                className={inputClass}
                value={itemStationId}
                onChange={(event) => setItemStationId(event.target.value)}
                aria-label={t('catalog.station')}
              >
                <option value="">{t('catalog.noStation')}</option>
                {stations.map((row) => (
                  <option key={row.id} value={row.id}>
                    {row.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                checked={itemAvailable}
                onChange={(event) => setItemAvailable(event.target.checked)}
              />
              <span>{t('catalog.availableOnCreate')}</span>
            </label>
            <button type="submit" className={buttonClass} disabled={busy}>
              {t('catalog.addItem')}
            </button>
          </form>

          {items.length === 0 && !loading ? (
            <p className="text-sm opacity-70">{t('catalog.empty')}</p>
          ) : (
            <ul className="flex flex-col gap-2">
              {items.map((row) => {
                const category = categories.find((value) => value.id === row.category_id);
                const station = stations.find((value) => value.id === row.station_id);
                if (editingItemId === row.id) {
                  return (
                    <li key={row.id} className="rounded border p-3">
                      <form
                        className="flex flex-wrap items-end gap-3"
                        onSubmit={(event) => submitItemEdit(event, row)}
                      >
                        <label className="flex flex-col gap-1 text-sm">
                          <span>{t('catalog.name')}</span>
                          <input
                            className={inputClass}
                            value={editItemName}
                            onChange={(event) => setEditItemName(event.target.value)}
                            aria-label={`تحرير الاسم ${row.name}`}
                            maxLength={120}
                            required
                          />
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                          <span>{t('catalog.nameAr')}</span>
                          <input
                            className={inputClass}
                            value={editItemNameAr}
                            onChange={(event) => setEditItemNameAr(event.target.value)}
                            aria-label={`تحرير الاسم العربي ${row.name}`}
                            maxLength={120}
                          />
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                          <span>{t('catalog.nameFr')}</span>
                          <input
                            className={inputClass}
                            value={editItemNameFr}
                            onChange={(event) => setEditItemNameFr(event.target.value)}
                            aria-label={`تحرير الاسم الفرنسي ${row.name}`}
                            maxLength={120}
                          />
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                          <span>{t('catalog.priceCents')}</span>
                          <input
                            className={inputClass}
                            type="number"
                            min={0}
                            step={1}
                            value={editItemPriceCents}
                            onChange={(event) => setEditItemPriceCents(event.target.value)}
                            aria-label={`تحرير السعر ${row.name}`}
                          />
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                          <span>{t('catalog.taxPct')}</span>
                          <input
                            className={inputClass}
                            type="number"
                            min={0}
                            max={100}
                            step="0.01"
                            value={editItemTaxPct}
                            onChange={(event) => setEditItemTaxPct(event.target.value)}
                            aria-label={`تحرير الضريبة ${row.name}`}
                          />
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                          <span>{t('catalog.category')}</span>
                          <select
                            className={inputClass}
                            value={editItemCategoryId}
                            onChange={(event) => setEditItemCategoryId(event.target.value)}
                          >
                            <option value="">{t('catalog.noCategory')}</option>
                            {categories.map((value) => (
                              <option key={value.id} value={value.id}>
                                {value.name}
                              </option>
                            ))}
                          </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                          <span>{t('catalog.station')}</span>
                          <select
                            className={inputClass}
                            value={editItemStationId}
                            onChange={(event) => setEditItemStationId(event.target.value)}
                          >
                            <option value="">{t('catalog.noStation')}</option>
                            {stations.map((value) => (
                              <option key={value.id} value={value.id}>
                                {value.name}
                              </option>
                            ))}
                          </select>
                        </label>
                        <label className="flex items-center gap-2 text-sm">
                          <input
                            type="checkbox"
                            checked={editItemAvailable}
                            onChange={(event) => setEditItemAvailable(event.target.checked)}
                            aria-label={`تحرير التوفر ${row.name}`}
                          />
                          <span>{t('catalog.available')}</span>
                        </label>
                        <button
                          type="button"
                          className={buttonClass}
                          disabled={busy}
                          onClick={(event) => submitItemEdit(event, row)}
                        >
                          {`حفظ ${row.name}`}
                        </button>
                        <button
                          type="button"
                          className="rounded border p-2 text-sm"
                          disabled={busy}
                          onClick={cancelEditingItem}
                        >
                          إلغاء
                        </button>
                      </form>
                    </li>
                  );
                }
                return (
                  <li
                    key={row.id}
                    className="flex flex-wrap items-center justify-between gap-3 rounded border p-2 text-sm"
                  >
                    <span className="flex items-center gap-2">
                      <span className="font-semibold">{row.name}</span>
                      {row.name_ar ? <span className="opacity-70">{row.name_ar}</span> : null}
                    </span>
                    <span className="flex flex-wrap items-center gap-3">
                      <span className="opacity-80">{formatPriceCents(row.price_cents)}</span>
                      <span className="opacity-80">{`${bpsToTaxPercent(row.tax_rate_bps)}%`}</span>
                      <span className="opacity-70">
                        {category?.name ?? t('catalog.noCategory')}
                      </span>
                      <span className="opacity-70">{station?.name ?? t('catalog.noStation')}</span>
                      <span className={row.available ? 'text-green-700' : 'text-red-700'}>
                        {row.available ? t('catalog.available') : t('catalog.unavailable')}
                      </span>
                      <button
                        type="button"
                        className="rounded border px-2 py-1"
                        aria-label={`تعديل ${row.name}`}
                        disabled={busy}
                        onClick={() => startEditingItem(row)}
                      >
                        تعديل
                      </button>
                      <button
                        type="button"
                        className="rounded border px-2 py-1"
                        aria-label={`${t('catalog.toggleAvailability')} ${row.name}`}
                        disabled={busy}
                        onClick={() => toggleAvailability(row)}
                      >
                        {t('catalog.toggleAvailability')}
                      </button>
                      <button
                        type="button"
                        className="rounded border border-red-400 px-2 py-1 text-red-700"
                        aria-label={`${t('catalog.archive')} ${row.name}`}
                        disabled={busy}
                        onClick={() => archiveItemRow(row.id)}
                      >
                        {t('catalog.archive')}
                      </button>
                    </span>
                  </li>
                );
              })}
            </ul>
          )}
        </section>
      ) : null}
      {tab === 'combos' ? (
        <section className="flex flex-col gap-4" aria-label={t('catalog.tabCombos')}>
          <form className="flex flex-wrap items-end gap-3" onSubmit={submitCombo}>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.comboName')}</span>
              <input
                className={inputClass}
                value={comboName}
                onChange={(event) => setComboName(event.target.value)}
                aria-label="اسم الكومبو"
                maxLength={120}
                required
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.comboPrice')}</span>
              <input
                className={inputClass}
                type="number"
                min={0}
                step={1}
                value={comboPriceCents}
                onChange={(event) => setComboPriceCents(event.target.value)}
                aria-label="سعر الكومبو"
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.taxPct')}</span>
              <input
                className={inputClass}
                type="number"
                min={0}
                max={100}
                step="0.01"
                value={comboTaxPct}
                onChange={(event) => setComboTaxPct(event.target.value)}
                aria-label="ضريبة الكومبو"
              />
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.comboItem')}</span>
              <select
                className={inputClass}
                value={comboItemId}
                onChange={(event) => setComboItemId(event.target.value)}
                aria-label="صنف الكومبو"
              >
                <option value="">اختر صنفاً</option>
                {items.map((row) => (
                  <option key={row.id} value={row.id}>
                    {row.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="flex flex-col gap-1 text-sm">
              <span>{t('catalog.comboQuantity')}</span>
              <input
                className={inputClass}
                type="number"
                min={1}
                step={1}
                value={comboQuantity}
                onChange={(event) => setComboQuantity(event.target.value)}
              />
            </label>
            <button
              type="button"
              className={buttonClass}
              disabled={busy}
              onClick={(event) => submitCombo(event)}
            >
              إضافة كومبو
            </button>
          </form>

          {combos.length === 0 && !loading ? (
            <p className="text-sm opacity-70">{t('catalog.empty')}</p>
          ) : (
            <ul className="flex flex-col gap-2">
              {combos.map((row) => (
                <li
                  key={row.id}
                  className="flex items-center justify-between gap-3 rounded border p-2 text-sm"
                >
                  <span className="font-semibold">{row.name}</span>
                  <span className="opacity-70">{formatPriceCents(row.price_cents)}</span>
                </li>
              ))}
            </ul>
          )}
        </section>
      ) : null}
    </main>
  );
}
