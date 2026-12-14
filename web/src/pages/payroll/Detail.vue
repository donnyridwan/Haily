<!--
  Payroll · one period. Draft: edit panel per row, copy from last month, publish.
  Published: payslip preview per row, reopen for correction. Downloads in both.
-->
<template>
	<PageHeader :title="data ? periodName : t('payroll.title')" back="/payroll" :crumb="t('payroll.title')">
		<template v-if="data && !viewport.phone">
			<template v-if="draft">
				<Button :disabled="busy" :label="t('payroll.copy_previous')" @click="copyPrevious">
					<template #prefix><Icon name="repeat" :size="14" /></template>
				</Button>
				<DownloadLink :href="exportHref">{{ t('payroll.download_summary') }}</DownloadLink>
				<Button variant="solid" :disabled="busy || filled === 0" :label="t('payroll.publish')" @click="publishOpen = true">
					<template #prefix><Icon name="send" :size="14" /></template>
				</Button>
			</template>
			<template v-else>
				<DownloadLink :href="exportHref">{{ t('payroll.download_summary') }}</DownloadLink>
				<Button :disabled="busy" :label="t('payroll.reopen')" @click="reopenOpen = true">
					<template #prefix><Icon name="unlock" :size="14" /></template>
				</Button>
			</template>
		</template>
		<Button
			v-else-if="data"
			variant="ghost"
			:disabled="busy"
			:aria-label="t(draft ? 'payroll.copy_previous' : 'payroll.reopen')"
			@click="draft ? copyPrevious() : (reopenOpen = true)"
		>
			<template #icon><Icon :name="draft ? 'repeat' : 'unlock'" :size="16" /></template>
		</Button>
	</PageHeader>

	<div class="flex flex-col gap-4 p-4 md:p-6">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!data || !status" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<template v-else>
			<div class="flex flex-wrap items-center gap-x-3 gap-y-2">
				<StatusBadge :tone="status.tone" :label="status.label" />
				<span class="min-w-0 flex-1 text-p-sm text-ink-gray-5">
					{{ viewport.phone && draft ? t('payroll.filled_of', { n: filled, total: data.rows.length }) : draft ? t('payroll.draft_hint') : publishedHint }}
				</span>
			</div>

			<div class="flex items-center justify-between gap-3 rounded-lg bg-surface-gray-2 px-3.5 py-3 text-ink-gray-8 md:hidden">
				<span class="text-p-sm text-ink-gray-5">{{ t('payroll.total_paid') }}</span>
				<span class="text-lg tabular-nums">{{ formatRupiah(data.totals.take_home) }}</span>
			</div>

			<div class="flex flex-wrap items-center gap-3">
				<TextInput v-model="search" type="search" class="w-full md:w-56" :placeholder="t('payroll.search')" :aria-label="t('payroll.search')">
					<template #prefix><Icon name="search" :size="14" class="text-ink-gray-5" /></template>
				</TextInput>
				<Select
					v-if="locations.length > 1"
					v-model="locationId"
					class="w-full md:w-52"
					:options="locationOptions"
					:aria-label="t('common.location')"
					:empty-text="t('common.no_results')"
				>
					<template #prefix><Icon name="mapPin" :size="14" class="text-ink-gray-5" /></template>
				</Select>
				<span class="text-p-sm text-ink-gray-5 md:ml-auto">{{ t('payroll.notes_hint') }}</span>
			</div>

			<Empty v-if="!data.rows.length" icon="users" :title="t('payroll.no_employees')" />
			<template v-else>
				<PayTable :rows="rows" :totals="data.totals" :draft="draft" @open="openRow" />
				<p v-if="!rows.length" class="text-p-sm text-ink-gray-5">{{ t('common.no_results') }}</p>
			</template>

			<!-- Phone: the main action stays in reach above the tab bar while the list scrolls. -->
			<div class="sticky bottom-0 -mx-4 bg-surface-base px-4 py-3 md:hidden">
				<Button v-if="draft" variant="solid" size="lg" class="w-full" :disabled="busy || filled === 0" :label="t('payroll.publish')" @click="publishOpen = true">
					<template #prefix><Icon name="send" :size="18" /></template>
				</Button>
				<DownloadLink v-else size="lg" full :href="exportHref">{{ t('payroll.download_summary') }}</DownloadLink>
			</div>

			<EditPayPanel v-model:open="editOpen" :period="data.period" :row="editRow" @saved="reload" />
			<SlipDialog v-model:open="slipOpen" :period-id="id" :employee-id="slipRow?.employee_id ?? null" :name="slipRow?.name ?? ''" />
			<PublishDialog
				v-model:open="publishOpen"
				:period="periodName"
				:filled="filled"
				:total="data.totals.take_home"
				:unfilled="unfilledNames"
				:busy="busy"
				@confirm="publish"
			/>
			<Modal v-model:open="reopenOpen" :title="t('payroll.reopen_title', { period: periodName })">
				<p class="text-p-base text-ink-gray-7">{{ t('payroll.reopen_text') }}</p>
				<template #actions="{ close }">
					<div class="flex justify-end gap-2">
						<Button :label="t('common.cancel')" @click="close" />
						<Button variant="solid" :loading="busy" :label="t('payroll.reopen')" @click="reopen">
							<template #prefix><Icon name="unlock" :size="14" /></template>
						</Button>
					</div>
				</template>
			</Modal>
		</template>
	</div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useRoute } from 'vue-router';
import { Button, ErrorMessage, Select, TextInput } from 'frappe-ui';
import { ApiError, get, post, qs } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon, Modal, StatusBadge, toast } from '#lib/components/index.js';
import { formatDate, formatMonth, isoDate } from '#lib/format.js';
import { formatRupiah, i18n, t, tError } from '#lib/i18n/index.js';
import DownloadLink from '#lib/payroll/DownloadLink.vue';
import EditPayPanel from '#lib/payroll/EditPayPanel.vue';
import { periodStatus } from '#lib/payroll/notes.js';
import PayTable from '#lib/payroll/PayTable.vue';
import PublishDialog from '#lib/payroll/PublishDialog.vue';
import SlipDialog from '#lib/payroll/SlipDialog.vue';
import type { DetailRow, PeriodDetail } from '#lib/payroll/types.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';

type Location = { id: number; name: string };

const route = useRoute();
const id = computed(() => Number(route.params.id));
const locationId = ref('');
const search = ref('');
const busy = ref(false);

const { data, error, reload } = useGet<PeriodDetail>(() => `/payroll/periods/${id.value}${qs({ location_id: locationId.value })}`);
const locations = ref<Location[]>([]);
get<Location[]>('/locations')
	.then((l) => (locations.value = l))
	.catch(() => {});
const locationOptions = computed(() => [
	{ label: `${t('common.location_filter')} ${t('common.all')}`, value: '' },
	...locations.value.map((l) => ({ label: `${t('common.location_filter')} ${l.name}`, value: String(l.id) }))
]);

const editOpen = ref(false);
const editRow = ref<DetailRow | null>(null);
const slipOpen = ref(false);
const slipRow = ref<DetailRow | null>(null);
const publishOpen = ref(false);
const reopenOpen = ref(false);

const draft = computed(() => data.value?.period.status === 'draft');
const periodName = computed(() => (data.value ? formatMonth(data.value.period.year, data.value.period.month) : ''));
const status = computed(() => (data.value ? periodStatus(data.value.period) : null));
const rows = computed(() => {
	const q = search.value.trim().toLowerCase();
	return (data.value?.rows ?? []).filter((r) => !q || r.name.toLowerCase().includes(q));
});
const filled = computed(() => (data.value?.rows ?? []).filter((r) => r.item).length);
const unfilledNames = computed(() => (data.value?.rows ?? []).filter((r) => !r.item).map((r) => r.name));
const exportHref = computed(() => `/api/v1/payroll/periods/${id.value}/export?lang=${i18n.locale}`);
const publishedHint = computed(() => {
	const p = data.value?.period;
	if (!p?.published_at) return '';
	return t('payroll.published_hint', {
		date: formatDate(isoDate(new Date(p.published_at), session.tz)),
		name: (p.published_by_name ?? '–').split(' ')[0],
		n: data.value?.rows.length ?? 0
	});
});

function openRow(r: DetailRow) {
	if (draft.value) {
		editRow.value = r;
		editOpen.value = true;
	} else {
		slipRow.value = r;
		slipOpen.value = true;
	}
}

async function act(path: string, done: (r: Record<string, number>) => void, body?: unknown) {
	busy.value = true;
	try {
		done(await post<Record<string, number>>(`/payroll/periods/${id.value}/${path}`, body));
		await reload();
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
	} finally {
		busy.value = false;
	}
}
const copyPrevious = () => act('copy-previous', (r) => toast.show(t('payroll.copied', { n: r.copied ?? 0 }), 'ok'));
const publish = (notify: boolean) =>
	act(
		'publish',
		(r) => {
			publishOpen.value = false;
			toast.show(t('payroll.published_toast', { n: r.slips ?? 0 }), 'ok');
		},
		{ notify }
	);
const reopen = () =>
	act('reopen', () => {
		reopenOpen.value = false;
		toast.show(t('payroll.reopened_toast'), 'ok');
	});
</script>
