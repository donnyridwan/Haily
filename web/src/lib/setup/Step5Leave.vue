<!-- Setup 5 · leave: yearly allowance and which leave types employees can request. -->
<template>
	<LoadError v-if="loadError" :code="loadError" @retry="load" />
	<p v-else-if="!types" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<form v-else id="step-form" class="flex flex-col gap-4" @submit.prevent="submit">
		<div class="flex flex-col gap-1.5 md:max-w-64">
			<label class="text-sm text-ink-gray-6" for="setup-days">{{ t('setup.annual_days') }}</label>
			<NumberUnit id="setup-days" v-model="days" size="md" :unit="t('setup.days_per_year')" :min="0" :max="365" />
		</div>
		<div class="flex flex-col gap-1.5">
			<span class="text-sm text-ink-gray-6">{{ t('setup.active_types') }}</span>
			<ul class="divide-y divide-outline-gray-1 rounded-6 border border-outline-gray-2">
				<li v-for="lt in types" :key="lt.id" class="flex min-h-12 items-center gap-3 px-3.5 py-1.5">
					<span class="grid size-7 flex-none place-items-center rounded-3 bg-surface-gray-2 text-ink-gray-7"><Icon :name="ICONS[lt.code ?? ''] ?? 'file'" :size="14" /></span>
					<span class="flex min-w-0 flex-1 flex-col">
						<span class="text-base-medium text-ink-gray-8">{{ leaveTypeName(lt) }}</span>
						<span class="text-sm text-ink-gray-5">{{ sub(lt) }}</span>
					</span>
					<Toggle v-model:checked="lt.active" :label="leaveTypeName(lt)" />
				</li>
			</ul>
			<p class="text-p-sm text-ink-gray-6">{{ t('setup.types_help') }}</p>
		</div>
		<ErrorMessage v-if="error" :message="tError(error)" />
	</form>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { ErrorMessage } from 'frappe-ui';
import { ApiError, get, patch } from '#lib/api/client.js';
import Icon from '#lib/components/Icon.vue';
import type { IconName } from '#lib/components/icons.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import NumberUnit from '#lib/settings/NumberUnit.vue';
import Toggle from '#lib/settings/Toggle.vue';
import { leaveTypeName } from '#lib/settings/names.js';
import type { BusinessSettings, LeaveType } from '#lib/settings/types.js';

const busy = defineModel<boolean>('busy', { default: false });
const emit = defineEmits<{ done: [] }>();

const days = ref(12);
const types = ref<LeaveType[] | null>(null);
let initial = new Map<number, boolean>();
const loadError = ref<string | null>(null);
const error = ref<string | null>(null);

const ICONS: Record<string, IconName> = { annual: 'sun', sick: 'heart', personal: 'calendar' };

async function load() {
	loadError.value = null;
	try {
		const [biz, lt] = await Promise.all([get<BusinessSettings>('/settings/business'), get<LeaveType[]>('/leave-types')]);
		days.value = biz.default_leave_days;
		initial = new Map(lt.map((x) => [x.id, x.active]));
		types.value = lt;
	} catch (err) {
		loadError.value = err instanceof ApiError ? err.code : 'unknown';
	}
}
onMounted(load);

function sub(lt: LeaveType): string {
	if (lt.deducts_quota) return t('setup.type_deducts');
	if (lt.needs_attachment) return t('setup.type_attachment');
	return t('setup.type_no_deduct');
}

async function submit() {
	busy.value = true;
	error.value = null;
	try {
		for (const lt of types.value ?? []) {
			if (initial.get(lt.id) !== lt.active) await patch(`/settings/leave-types/${lt.id}`, { active: lt.active });
		}
		await patch('/settings/business', { default_leave_days: Number(days.value) || 0 });
		await session.refresh();
		emit('done');
	} catch (err) {
		error.value = err instanceof ApiError ? err.code : 'unknown';
	} finally {
		busy.value = false;
	}
}
</script>
