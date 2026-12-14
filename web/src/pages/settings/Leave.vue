<!-- 08.6 Leave & time-off types and reimbursement categories. Changes apply per row. -->
<template>
	<SettingsTitle :title="t('settings.nav.leave')" :subtitle="t('settings.leave.subtitle')" />

	<LoadError v-if="loadError" :code="loadError" @retry="load" />
	<p v-else-if="!types || !cats" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<div v-else class="grid max-w-4xl items-start gap-4 lg:grid-cols-2">
		<SettingsCard icon="sun" :title="t('settings.leave.types_title')">
			<template #actions>
				<Button :label="t('common.add')" @click="openType(null)"><template #prefix><Icon name="plus" /></template></Button>
			</template>
			<div v-for="lt in types" :key="lt.id" class="flex min-h-[52px] items-center gap-2.5 border-b border-outline-gray-1 px-4 py-2 last:border-b-0">
				<span class="flex min-w-0 flex-1 flex-col gap-0.5">
					<span class="truncate text-base-medium text-ink-gray-8">{{ leaveTypeName(lt) }}</span>
					<span class="text-sm text-ink-gray-5">{{ lt.code ? t('settings.leave.builtin') : t('settings.leave.custom') }}</span>
				</span>
				<StatusBadge v-if="!lt.active" :label="t('status.inactive')" />
				<span class="text-sm text-ink-gray-5 max-md:hidden">{{ t('settings.leave.deducts') }}</span>
				<Toggle v-model:checked="lt.deducts_quota" :label="`${t('settings.leave.deducts')} · ${leaveTypeName(lt)}`" @change="setDeducts(lt, $event)" />
				<Button variant="ghost" :aria-label="`${t('common.edit')} · ${leaveTypeName(lt)}`" @click="openType(lt)"><template #icon><Icon name="edit" /></template></Button>
			</div>
			<template #foot>
				<div class="flex items-center gap-2.5">
					<label class="flex-1 text-base text-ink-gray-7" for="default-days">{{ t('settings.leave.default_days') }}</label>
					<NumberUnit id="default-days" v-model="defaultDays" :unit="t('settings.leave.days')" :min="0" :max="365" :width="110" @change="saveDefaultDays" />
				</div>
			</template>
		</SettingsCard>

		<SettingsCard icon="receipt" :title="t('settings.leave.categories_title')">
			<template #actions>
				<Button :label="t('common.add')" @click="openCategory(null)"><template #prefix><Icon name="plus" /></template></Button>
			</template>
			<div v-for="c in cats" :key="c.id" class="flex min-h-[52px] items-center gap-2.5 border-b border-outline-gray-1 px-4 py-2 last:border-b-0">
				<span class="flex min-w-0 flex-1 flex-col gap-0.5">
					<span class="truncate text-base-medium text-ink-gray-8">{{ categoryName(c) }}</span>
					<span class="text-sm text-ink-gray-5">{{ c.code ? t('settings.leave.builtin') : t('settings.leave.custom') }}</span>
				</span>
				<StatusBadge v-if="!c.active" :label="t('status.inactive')" />
				<Button variant="ghost" :aria-label="`${t('common.edit')} · ${categoryName(c)}`" @click="openCategory(c)"><template #icon><Icon name="edit" /></template></Button>
			</div>
		</SettingsCard>
	</div>

	<Modal v-model:open="open" :title="dialogTitle" size="md">
		<form v-if="edit" id="type-form" class="flex flex-col gap-4" @submit.prevent="save">
			<TextInput v-if="edit.code" :model-value="edit.kind === 'type' ? leaveTypeName(edit) : categoryName(edit)" :label="t('settings.leave.name')" :description="t('settings.leave.builtin_name')" disabled />
			<TextInput v-else v-model="edit.name" :label="t('settings.leave.name')" required maxlength="60" :error="error?.field === 'name' ? tError(error.code) : undefined" />
			<template v-if="edit.kind === 'type'">
				<Select v-if="edit.id === null" v-model="edit.category" class="w-full" :label="t('settings.leave.group')" :options="groups" :empty-text="t('common.no_results')" />
				<div class="flex items-center gap-3">
					<span class="flex min-w-0 flex-1 flex-col gap-0.5"><span class="text-base-medium text-ink-gray-8">{{ t('settings.leave.deducts') }}</span><span class="text-p-sm text-ink-gray-5">{{ t('settings.leave.deducts_text') }}</span></span>
					<Toggle v-model:checked="edit.deducts_quota" :label="t('settings.leave.deducts')" />
				</div>
				<div class="flex items-center gap-3">
					<span class="flex min-w-0 flex-1 flex-col gap-0.5"><span class="text-base-medium text-ink-gray-8">{{ t('settings.leave.needs_attachment') }}</span><span class="text-p-sm text-ink-gray-5">{{ t('settings.leave.needs_attachment_text') }}</span></span>
					<Toggle v-model:checked="edit.needs_attachment" :label="t('settings.leave.needs_attachment')" />
				</div>
			</template>
			<div class="flex items-center gap-3">
				<span class="flex min-w-0 flex-1 flex-col gap-0.5"><span class="text-base-medium text-ink-gray-8">{{ t('status.active') }}</span><span class="text-p-sm text-ink-gray-5">{{ t('settings.leave.active_text') }}</span></span>
				<Toggle v-model:checked="edit.active" :label="t('status.active')" />
			</div>
			<ErrorMessage v-if="error && error.field !== 'name'" role="alert" :message="tError(error.code)" />
		</form>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" type="submit" form="type-form" :disabled="saving" :label="t('common.save')">
					<template #prefix><Icon name="check" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Button, ErrorMessage, Select, TextInput } from 'frappe-ui';
import { ApiError, get, patch, post } from '#lib/api/client.js';
import { Icon, Modal, StatusBadge, toast } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import NumberUnit from '#lib/settings/NumberUnit.vue';
import SettingsCard from '#lib/settings/SettingsCard.vue';
import SettingsTitle from '#lib/settings/SettingsTitle.vue';
import Toggle from '#lib/settings/Toggle.vue';
import { categoryName, leaveTypeName } from '#lib/settings/names.js';
import type { BusinessSettings, Category, LeaveType } from '#lib/settings/types.js';

const types = ref<LeaveType[] | null>(null);
const cats = ref<Category[] | null>(null);
const defaultDays = ref(12);
const loadError = ref<string | null>(null);

type Edit =
	| { kind: 'type'; id: number | null; code: string | null; name: string; category: LeaveType['category']; deducts_quota: boolean; needs_attachment: boolean; active: boolean }
	| { kind: 'category'; id: number | null; code: string | null; name: string; active: boolean };
const edit = ref<Edit | null>(null);
const open = ref(false);
const error = ref<{ code: string; field?: string } | null>(null);
const saving = ref(false);
const groups = computed(() => (['leave', 'permit', 'sick'] as const).map((g) => ({ label: t(`settings.leave.group_${g}`), value: g })));

async function load() {
	loadError.value = null;
	try {
		const [lt, rc, biz] = await Promise.all([
			get<LeaveType[]>('/leave-types'),
			get<Category[]>('/reimbursement-categories'),
			get<BusinessSettings>('/settings/business')
		]);
		types.value = lt;
		cats.value = rc;
		defaultDays.value = biz.default_leave_days;
	} catch (err) {
		loadError.value = err instanceof ApiError ? err.code : 'unknown';
	}
}
onMounted(load);

function fail(err: unknown) {
	toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
}
async function setDeducts(lt: LeaveType, v: boolean) {
	try {
		await patch(`/settings/leave-types/${lt.id}`, { deducts_quota: v });
	} catch (err) {
		lt.deducts_quota = !v;
		fail(err);
	}
}
async function saveDefaultDays(v: number) {
	try {
		const b = await patch<BusinessSettings>('/settings/business', { default_leave_days: Number(v) || 0 });
		defaultDays.value = b.default_leave_days;
		toast.show(t('common.saved'));
		await session.refresh();
	} catch (err) {
		fail(err);
	}
}

function openType(lt: LeaveType | null) {
	edit.value = lt
		? { kind: 'type', ...lt }
		: { kind: 'type', id: null, code: null, name: '', category: 'leave', deducts_quota: false, needs_attachment: false, active: true };
	error.value = null;
	open.value = true;
}
function openCategory(c: Category | null) {
	edit.value = c ? { kind: 'category', ...c } : { kind: 'category', id: null, code: null, name: '', active: true };
	error.value = null;
	open.value = true;
}

async function save() {
	const e = edit.value;
	if (!e) return;
	saving.value = true;
	error.value = null;
	try {
		if (e.kind === 'type') {
			const body = { name: e.code ? undefined : e.name, deducts_quota: e.deducts_quota, needs_attachment: e.needs_attachment, active: e.active };
			if (e.id === null) {
				const { id } = await post<{ id: number }>('/settings/leave-types', { ...body, category: e.category });
				if (!e.active) await patch(`/settings/leave-types/${id}`, { active: false });
			} else await patch(`/settings/leave-types/${e.id}`, body);
		} else {
			const body = { name: e.code ? undefined : e.name, active: e.active };
			if (e.id === null) {
				const { id } = await post<{ id: number }>('/settings/reimbursement-categories', body);
				if (!e.active) await patch(`/settings/reimbursement-categories/${id}`, { active: false });
			} else await patch(`/settings/reimbursement-categories/${e.id}`, body);
		}
		open.value = false;
		toast.show(t('common.saved'));
		await load();
	} catch (err) {
		error.value = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
	} finally {
		saving.value = false;
	}
}

const dialogTitle = computed(() => {
	const e = edit.value;
	if (!e) return '';
	if (e.kind === 'type') return t(e.id === null ? 'settings.leave.add_type' : 'settings.leave.edit_type');
	return t(e.id === null ? 'settings.leave.add_category' : 'settings.leave.edit_category');
});
</script>
