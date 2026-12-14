<!-- Setup 4 · work hours: same hours on the chosen days, plus the late grace period. -->
<template>
	<LoadError v-if="loadError" :code="loadError" @retry="load" />
	<p v-else-if="!base" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<form v-else id="step-form" class="flex flex-col gap-4" @submit.prevent="submit">
		<fieldset class="flex flex-col gap-1.5">
			<legend class="mb-1.5 text-sm text-ink-gray-6">{{ t('setup.work_days') }}</legend>
			<div class="grid grid-cols-7 gap-1.5">
				<button
					v-for="d in [1, 2, 3, 4, 5, 6, 7]"
					:key="d"
					type="button"
					:class="[
						'h-9 rounded-4 border text-sm font-medium transition-colors',
						selected.includes(d) ? 'border-transparent bg-surface-gray-10 text-ink-base' : 'border-outline-gray-2 bg-surface-base text-ink-gray-6 hover:bg-surface-gray-2'
					]"
					:aria-pressed="selected.includes(d)"
					:aria-label="t(`weekday.${d}`)"
					@click="toggle(d)"
				>
					{{ t(`weekday_short.${d}`) }}
				</button>
			</div>
		</fieldset>
		<div class="grid grid-cols-2 gap-4">
			<TextInput type="time" size="md" :label="t('setup.start')" required :model-value="toTimeInput(start)" @update:model-value="start = parseHM(String($event)) ?? start" />
			<TextInput type="time" size="md" :label="t('setup.end')" required :model-value="toTimeInput(end)" @update:model-value="end = parseHM(String($event)) ?? end" />
		</div>
		<div class="flex flex-col gap-1.5">
			<label class="text-sm text-ink-gray-6" for="setup-grace">{{ t('setup.grace') }}</label>
			<NumberUnit id="setup-grace" v-model="grace" size="md" :unit="t('setup.minutes')" :min="0" :max="240" />
		</div>
		<div class="flex flex-col gap-2 rounded-6 bg-surface-gray-1 px-3.5 pb-3 pt-3.5" aria-hidden="true">
			<div class="flex h-2.5 overflow-hidden rounded-full bg-surface-gray-3">
				<span class="min-w-1.5 bg-surface-amber-5" :style="{ width: `${gracePct}%` }"></span>
				<span class="flex-1 bg-surface-gray-10"></span>
			</div>
			<div class="flex justify-between gap-2 font-mono text-xs text-ink-gray-5">
				<span>{{ t('setup.summary_start', { time: formatHM(start) }) }}</span>
				<span>{{ t('setup.summary_late', { time: formatHM(start + (Number(grace) || 0)) }) }}</span>
				<span>{{ t('setup.summary_end', { time: formatHM(end) }) }}</span>
			</div>
		</div>
		<ErrorMessage v-if="error" :message="error === 'no_days' ? t('setup.no_days') : tError(error)" />
	</form>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { ErrorMessage, TextInput } from 'frappe-ui';
import { ApiError, get, patch, put } from '#lib/api/client.js';
import { formatHM, parseHM, toTimeInput } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import NumberUnit from '#lib/settings/NumberUnit.vue';
import { weekFrom } from '#lib/settings/logic.js';
import type { BusinessSettings, WorkDay } from '#lib/settings/types.js';

const busy = defineModel<boolean>('busy', { default: false });
const emit = defineEmits<{ done: [] }>();

const base = ref<WorkDay[] | null>(null);
const selected = ref<number[]>([]);
const start = ref(480);
const end = ref(1020);
const grace = ref(10);
const loadError = ref<string | null>(null);
const error = ref<string | null>(null);

async function load() {
	loadError.value = null;
	try {
		const [days, biz] = await Promise.all([get<WorkDay[]>('/work-hours'), get<BusinessSettings>('/settings/business')]);
		const first = days.find((d) => d.is_workday);
		selected.value = days.filter((d) => d.is_workday).map((d) => d.weekday);
		start.value = first?.start_min ?? 480;
		end.value = first?.end_min ?? 1020;
		grace.value = biz.grace_minutes;
		base.value = days;
	} catch (err) {
		loadError.value = err instanceof ApiError ? err.code : 'unknown';
	}
}
onMounted(load);

function toggle(d: number) {
	selected.value = selected.value.includes(d) ? selected.value.filter((x) => x !== d) : [...selected.value, d];
}

const span = computed(() => (end.value > start.value ? end.value - start.value : end.value + 1440 - start.value));
const gracePct = computed(() => Math.min(100, ((Number(grace.value) || 0) / Math.max(span.value, 1)) * 100));

async function submit() {
	error.value = null;
	if (selected.value.length === 0) return void (error.value = 'no_days');
	if (start.value === end.value) return void (error.value = 'work_hours.same_start_end');
	busy.value = true;
	try {
		await put('/settings/work-hours', weekFrom(selected.value, start.value, end.value, base.value ?? []));
		await patch('/settings/business', { grace_minutes: Number(grace.value) || 0 });
		await session.refresh();
		emit('done');
	} catch (err) {
		error.value = err instanceof ApiError ? err.code : 'unknown';
	} finally {
		busy.value = false;
	}
}
</script>
