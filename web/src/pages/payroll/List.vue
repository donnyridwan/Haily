<!-- Payroll · periods (list view). Laptop: table; phone: one row per period with its status. -->
<template>
	<PageHeader :title="t('payroll.title')" :count="data?.rows.length || undefined">
		<template v-if="data">
			<Button v-if="viewport.phone" variant="ghost" :loading="opening" :aria-label="t('payroll.open_period', { month: nextName })" @click="open">
				<template #icon><Icon name="plus" :size="18" /></template>
			</Button>
			<Button v-else variant="solid" :loading="opening" :label="t('payroll.open_period', { month: nextName })" @click="open">
				<template #prefix><Icon name="plus" :size="14" /></template>
			</Button>
		</template>
	</PageHeader>
	<ListPage>
		<div v-if="error" class="p-4 md:p-5"><LoadError :code="error" @retry="reload" /></div>
		<p v-else-if="!data" class="px-4 py-10 text-center text-p-sm text-ink-gray-5 md:px-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!data.rows.length" class="py-16" icon="wallet" :title="t('payroll.empty_title')" :text="t('payroll.empty_text')" />
		<List v-else :columns="columns" class="list-row-px-4 md:list-row-px-5">
			<ListHeader v-if="!viewport.phone">
				<ListHeaderCell>{{ t('payroll.col_period') }}</ListHeaderCell>
				<ListHeaderCell>{{ t('payroll.col_status') }}</ListHeaderCell>
				<ListHeaderCell class="justify-end">{{ t('payroll.col_employees') }}</ListHeaderCell>
				<ListHeaderCell class="justify-end">{{ t('payroll.col_total') }}</ListHeaderCell>
				<ListHeaderCell>{{ t('payroll.col_published') }}</ListHeaderCell>
				<ListHeaderCell><span class="sr-only">{{ t('payroll.col_actions') }}</span></ListHeaderCell>
			</ListHeader>
			<ListRows :items="data.rows" :row-key="(r: PeriodRow) => r.period.id" v-slot="{ item: r }">
				<!-- Static row: a stretched link opens the period, the download sits above it. -->
				<ListRow class="py-2.5 hover:bg-surface-gray-2">
					<RouterLink :to="`/payroll/${r.period.id}`" class="absolute inset-0" :aria-label="formatMonth(r.period.year, r.period.month)" />
					<ListCell class="gap-2">
						<Icon name="calendar" :size="14" class="flex-none text-ink-gray-5" />
						<span class="flex min-w-0 flex-col">
							<span class="truncate text-base text-ink-gray-8">{{ formatMonth(r.period.year, r.period.month) }}</span>
							<span class="truncate text-sm text-ink-gray-5 md:hidden">{{ publishedText(r) }}</span>
						</span>
					</ListCell>
					<ListCell><StatusBadge :tone="periodStatus(r.period).tone" :label="periodStatus(r.period).label" /></ListCell>
					<ListCell class="justify-end text-base tabular-nums text-ink-gray-7 max-md:hidden">{{ r.employees }}</ListCell>
					<ListCell class="justify-end text-base tabular-nums text-ink-gray-8 max-md:hidden">{{ formatRupiah(r.total_take_home) }}</ListCell>
					<ListCell class="max-md:hidden">
						<span class="truncate text-base" :class="r.period.status === 'draft' ? 'text-ink-gray-5' : 'text-ink-gray-7'">{{ publishedText(r) }}</span>
					</ListCell>
					<ListCell class="justify-end max-md:hidden">
						<span v-if="r.period.status === 'draft'" class="flex items-center gap-0.5 text-sm-medium text-ink-gray-8">
							{{ t('payroll.continue') }}<Icon name="chevronRight" :size="14" />
						</span>
						<DownloadLink v-else class="relative" variant="ghost" :href="`/api/v1/payroll/periods/${r.period.id}/export?lang=${i18n.locale}`">
							{{ t('payroll.summary') }}
						</DownloadLink>
					</ListCell>
				</ListRow>
			</ListRows>
		</List>
		<template v-if="data?.rows.length" #footer>{{ t('ui2_payroll.periods_count', { n: data.rows.length }) }}</template>
	</ListPage>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { RouterLink, useRouter } from 'vue-router';
import { Button } from 'frappe-ui';
import { List, ListCell, ListHeader, ListHeaderCell, ListRow, ListRows } from 'frappe-ui/list';
import { ApiError, post } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon, StatusBadge, toast } from '#lib/components/index.js';
import { formatDate, formatMonth, isoDate } from '#lib/format.js';
import { formatRupiah, i18n, t, tError } from '#lib/i18n/index.js';
import { ListPage } from '#lib/layout/index.js';
import DownloadLink from '#lib/payroll/DownloadLink.vue';
import { periodStatus } from '#lib/payroll/notes.js';
import type { PeriodList, PeriodRow } from '#lib/payroll/types.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';

const router = useRouter();
const { data, error, reload } = useGet<PeriodList>('/payroll/periods');
const opening = ref(false);

const columns = {
	base: ['minmax(0,1fr)', 'auto'],
	md: ['minmax(0,1fr)', '170px', '90px', '150px', 'minmax(0,1.2fr)', '120px']
};

const firstName = (name: string | null) => (name ?? '').trim().split(/\s+/)[0] || '–';
const day = (ts: string) => formatDate(isoDate(new Date(ts), session.tz));
const nextName = computed(() => (data.value ? formatMonth(data.value.next.year, data.value.next.month) : ''));

function publishedText({ period: p, filled, employees }: PeriodRow): string {
	if (p.status === 'draft') return t('payroll.not_yet_filled', { n: filled, total: employees });
	if (p.reopened_at) return t('payroll.reopened_by', { date: day(p.reopened_at), name: firstName(p.reopened_by_name) });
	return t('payroll.published_by', { date: p.published_at ? day(p.published_at) : '–', name: firstName(p.published_by_name) });
}

async function open() {
	if (!data.value) return;
	opening.value = true;
	try {
		const r = await post<{ id: number }>('/payroll/periods', data.value.next);
		await router.push(`/payroll/${r.id}`);
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
	} finally {
		opening.value = false;
	}
}
</script>
