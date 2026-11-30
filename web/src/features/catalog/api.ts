import { api } from '../../app/api-client';
import {
  categoryFormSchema,
  categoryListSchema,
  categorySchema,
  itemFormSchema,
  itemListSchema,
  itemSchema,
  stationFormSchema,
  stationListSchema,
  stationSchema,
  toCategoryCreateRequest,
  toItemAvailabilityPatch,
  toItemCreateRequest,
  toItemUpdateRequest,
  toStationCreateRequest,
  modifierGroupListSchema,
  modifierGroupSchema,
  modifierGroupFormSchema,
  toModifierGroupCreateRequest,
  comboListSchema,
  comboSchema,
  comboFormSchema,
  toComboCreateRequest,
  type Category,
  type CategoryForm,
  type Item,
  type ItemForm,
  type ModifierGroup,
  type ModifierGroupForm,
  type Combo,
  type ComboForm,
  type Station,
  type StationForm,
} from './schemas';

// ----------------------------------------------------------------- categories

/** `GET /catalog/categories?include_archived=` */
export async function listCategories(includeArchived = false): Promise<Category[]> {
  const query = includeArchived ? '?include_archived=true' : '';
  return api(`/catalog/categories${query}`, categoryListSchema);
}

export async function createCategory(form: CategoryForm): Promise<Category> {
  const request = categoryFormSchema.parse(form);
  return api('/catalog/categories', categorySchema, {
    method: 'POST',
    body: JSON.stringify(toCategoryCreateRequest(request)),
  });
}

export async function updateCategory(id: string, form: CategoryForm): Promise<Category> {
  const request = categoryFormSchema.parse(form);
  return api(`/catalog/categories/${id}`, categorySchema, {
    method: 'PATCH',
    body: JSON.stringify(toCategoryCreateRequest(request)),
  });
}

/** Soft delete — the server flips `archived` and echoes the row. */
export function archiveCategory(id: string): Promise<Category> {
  return api(`/catalog/categories/${id}`, categorySchema, { method: 'DELETE' });
}

// ------------------------------------------------------------------- stations

export async function listStations(includeArchived = false): Promise<Station[]> {
  const query = includeArchived ? '?include_archived=true' : '';
  return api(`/catalog/stations${query}`, stationListSchema);
}

export async function createStation(form: StationForm): Promise<Station> {
  const request = stationFormSchema.parse(form);
  return api('/catalog/stations', stationSchema, {
    method: 'POST',
    body: JSON.stringify(toStationCreateRequest(request)),
  });
}

export function updateStation(id: string, form: StationForm): Promise<Station> {
  const request = stationFormSchema.parse(form);
  return api(`/catalog/stations/${id}`, stationSchema, {
    method: 'PATCH',
    body: JSON.stringify(toStationCreateRequest(request)),
  });
}

export function archiveStation(id: string): Promise<Station> {
  return api(`/catalog/stations/${id}`, stationSchema, { method: 'DELETE' });
}

// ---------------------------------------------------------------------- items

export async function listItems(includeArchived = false): Promise<Item[]> {
  const query = includeArchived ? '?include_archived=true' : '';
  return api(`/catalog/items${query}`, itemListSchema);
}

export async function createItem(form: ItemForm): Promise<Item> {
  const request = itemFormSchema.parse(form);
  return api('/catalog/items', itemSchema, {
    method: 'POST',
    body: JSON.stringify(toItemCreateRequest(request)),
  });
}

/** Availability-only toggle (`availability.write` role on the server). */
export function setItemAvailability(id: string, available: boolean): Promise<Item> {
  return api(`/catalog/items/${id}`, itemSchema, {
    method: 'PATCH',
    body: JSON.stringify(toItemAvailabilityPatch(available)),
  });
}

export function updateItem(id: string, form: ItemForm): Promise<Item> {
  const request = itemFormSchema.parse(form);
  return api(`/catalog/items/${id}`, itemSchema, {
    method: 'PATCH',
    body: JSON.stringify(toItemUpdateRequest(request)),
  });
}

export function archiveItem(id: string): Promise<Item> {
  return api(`/catalog/items/${id}`, itemSchema, { method: 'DELETE' });
}

// ------------------------------------------------------------- modifiers

export async function listModifierGroups(includeArchived = false): Promise<ModifierGroup[]> {
  const query = includeArchived ? '?include_archived=true' : '';
  return api(`/catalog/modifier-groups${query}`, modifierGroupListSchema);
}

export async function createModifierGroup(form: ModifierGroupForm): Promise<ModifierGroup> {
  const request = modifierGroupFormSchema.parse(form);
  return api('/catalog/modifier-groups', modifierGroupSchema, {
    method: 'POST',
    body: JSON.stringify(toModifierGroupCreateRequest(request)),
  });
}

// ------------------------------------------------------------------ combos

export async function listCombos(includeArchived = false): Promise<Combo[]> {
  const query = includeArchived ? '?include_archived=true' : '';
  return api(`/catalog/combos${query}`, comboListSchema);
}

export async function createCombo(form: ComboForm): Promise<Combo> {
  const request = comboFormSchema.parse(form);
  return api('/catalog/combos', comboSchema, {
    method: 'POST',
    body: JSON.stringify(toComboCreateRequest(request)),
  });
}
