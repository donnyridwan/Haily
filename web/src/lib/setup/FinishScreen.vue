<!-- Setup done: summary of the six steps; skipped ones link back to their step. -->
<template>
	<div class="flex min-h-dvh flex-col items-center bg-surface-base md:justify-center md:bg-surface-gray-1 md:px-4 md:py-10">
		<main class="flex w-full flex-1 flex-col items-center gap-6 px-4 pb-6 pt-10 md:max-w-[540px] md:flex-none md:rounded-7 md:border md:border-outline-gray-2 md:bg-surface-base md:px-9 md:pb-7 md:pt-9 md:shadow-sm">
			<span class="grid size-14 place-items-center rounded-full bg-surface-gray-10 text-ink-base" aria-hidden="true"><Icon name="check" :size="26" /></span>
			<div class="flex flex-col gap-1.5 text-center">
				<h1 class="text-2xl-semibold text-ink-gray-9">{{ t('setup.done_title', { name: session.info?.business.name ?? '' }) }}</h1>
				<p class="text-p-base text-ink-gray-5">
					{{ setup?.complete ? t('setup.done_text_all') : t('setup.done_text', { done: setup?.done ?? 0, total: setup?.total ?? 6 }) }}
				</p>
			</div>
			<ul class="w-full divide-y divide-outline-gray-1 rounded-6 border border-outline-gray-2">
				<li v-for="r in rows" :key="r.key" class="flex min-h-10 items-center gap-2.5 px-3.5 py-1.5 text-base">
					<span
						:class="['grid size-[18px] flex-none place-items-center rounded-full border', r.done ? 'border-transparent bg-surface-gray-10 text-ink-base' : 'border-outline-gray-3']"
						aria-hidden="true"
					>
						<Icon v-if="r.done" name="check" :size="11" />
					</span>
					<span class="w-[84px] flex-none font-medium text-ink-gray-8 md:w-[100px]">{{ t(`setup.step_${r.key}`) }}</span>
					<span class="min-w-0 flex-1 truncate text-ink-gray-5">{{ r.value || (r.done ? '' : t('setup.skipped')) }}</span>
					<Button v-if="!r.done" size="sm" :route="`/setup?step=${STEP[r.key]}`" :label="t('setup.set_later')" />
				</li>
			</ul>
			<div class="flex w-full gap-2.5 max-md:mt-auto max-md:flex-col-reverse">
				<Button class="w-full md:flex-1" size="md" :label="t('setup.install')" @click="installOpen = true">
					<template #prefix><Icon name="smartphone" /></template>
				</Button>
				<Button class="w-full md:flex-1" variant="solid" size="md" route="/" :label="t('setup.go_home')">
					<template #suffix><Icon name="arrowRight" /></template>
				</Button>
			</div>
		</main>
	</div>

	<Modal v-model:open="installOpen" :title="t('setup.install')" size="md">
		<div class="flex flex-col gap-3">
			<p class="text-p-base text-ink-gray-7">{{ t('setup.install_text') }}</p>
			<div class="flex items-center gap-2 rounded-4 border border-outline-gray-2 bg-surface-gray-1 py-1.5 pl-3 pr-1.5">
				<code class="min-w-0 flex-1 overflow-x-auto font-mono text-base text-ink-gray-8">{{ origin }}</code>
				<Button :label="t('common.copy')" @click="copyAddress">
					<template #prefix><Icon name="copy" /></template>
				</Button>
			</div>
			<template v-if="apkUrl">
				<p class="text-p-base text-ink-gray-7">{{ t('setup.install_apk') }}</p>
				<Button class="w-full" :href="apkUrl" :label="t('auth.app_download')">
					<template #prefix><Icon name="download" /></template>
				</Button>
			</template>
		</div>
	</Modal>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Button } from 'frappe-ui';
import { get } from '#lib/api/client.js';
import type { Manifest } from '#lib/app/native.js';
import Icon from '#lib/components/Icon.vue';
import Modal from '#lib/components/Modal.vue';
import { toast } from '#lib/components/toast.js';
import { formatHM } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import { daysSummary, tzShort } from '#lib/settings/logic.js';
import type { BusinessSettings, Location, WorkDay } from '#lib/settings/types.js';

const props = withDefaults(defineProps<{ sent?: number }>(), { sent: 0 });

const biz = ref<BusinessSettings | null>(null);
const locations = ref<Location[]>([]);
const days = ref<WorkDay[]>([]);
const employees = ref(0);
const installOpen = ref(false);
const apkUrl = ref<string | null>(null);
const origin = location.origin;

onMounted(() => {
	get<BusinessSettings>('/settings/business').then((b) => (biz.value = b)).catch(() => {});
	get<Location[]>('/locations').then((l) => (locations.value = l)).catch(() => {});
	get<WorkDay[]>('/work-hours').then((d) => (days.value = d)).catch(() => {});
	get<unknown[]>('/employees').then((e) => (employees.value = e.length)).catch(() => {});
	get<Manifest>('/app/manifest').then((m) => (apkUrl.value = m.apk_url)).catch(() => {});
});

const setup = computed(() => session.info?.setup);
const stateOf = (key: string) => setup.value?.steps.find((s) => s.key === key)?.state ?? 'todo';
const STEP: Record<string, number> = { location: 3, hours: 4, leave: 5, employees: 6 };

const rows = computed(() => {
	const work = days.value.filter((d) => d.is_workday);
	const first = work[0];
	const loc = locations.value[0];
	const leaveDays = biz.value?.default_leave_days ?? 12;
	return [
		{ key: 'business', value: `${session.info?.business.name ?? ''} · ${tzShort(session.tz)}` },
		{ key: 'admin', value: session.user?.name ?? '' },
		{ key: 'location', value: loc ? t('setup.location_value', { name: loc.name, radius: loc.radius_m }) : '' },
		{
			key: 'hours',
			value: first
				? `${daysSummary(
						work.map((d) => d.weekday),
						(d) => t(`weekday_short.${d}`)
					)}, ${formatHM(first.start_min)}–${formatHM(first.end_min)}`
				: ''
		},
		{ key: 'leave', value: stateOf('leave') === 'done' ? t('setup.leave_value', { n: leaveDays }) : t('setup.leave_skipped', { n: leaveDays }) },
		{
			key: 'employees',
			value: props.sent > 0 ? t('setup.invites_sent', { n: props.sent }) : employees.value > 0 ? t('setup.employees_value', { n: employees.value }) : ''
		}
	].map((r) => ({ ...r, done: ['business', 'admin'].includes(r.key) || stateOf(r.key) === 'done' }));
});

async function copyAddress() {
	try {
		await navigator.clipboard.writeText(origin);
		toast.show(t('common.copied'));
	} catch {
		toast.show(tError('unknown'), 'error');
	}
}
</script>
