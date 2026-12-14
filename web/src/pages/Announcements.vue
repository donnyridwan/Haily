<!-- Announcements: list, write panel and detail; policies and surveys tabs (`?tab=`). -->
<template>
	<PageHeader :title="t('announcements.title')" :count="count || undefined">
		<Button variant="solid" :label="viewport.phone ? undefined : t(WRITE[tab].label)" :aria-label="t(WRITE[tab].label)" @click="openWrite">
			<template v-if="viewport.phone" #icon><Icon :name="WRITE[tab].icon" :size="16" /></template>
			<template v-else #prefix><Icon :name="WRITE[tab].icon" :size="14" /></template>
		</Button>
	</PageHeader>
	<ListPage>
		<template #toolbar>
			<TabButtons :aria-label="t('announcements.title')" :options="tabOptions" :model-value="tab" />
			<span class="text-p-sm text-ink-gray-5 max-lg:hidden">{{ t(LEAD[tab]) }}</span>
		</template>

		<PolicyTab v-if="tab === 'policies'" v-model:write-open="policyWrite" v-model:count="tabCount" :locations="locations" />
		<SurveyTab v-else-if="tab === 'surveys'" v-model:write-open="surveyWrite" v-model:count="tabCount" :locations="locations" />
		<div v-else-if="error" class="p-4 md:p-5"><LoadError :code="error" @retry="reload" /></div>
		<p v-else-if="!rows" class="px-4 py-10 text-center text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!rows.length" icon="megaphone" :title="t('announcements.empty_title')" :text="t('announcements.empty_text')">
			<Button variant="solid" :label="t('announcements.write')" @click="writeOpen = true">
				<template #prefix><Icon name="edit" :size="14" /></template>
			</Button>
		</Empty>
		<List v-else class="list-row-px-4 md:list-row-px-5" :columns="{ base: ['minmax(0,1fr)'], md: ['minmax(0,1fr)', '170px', '170px', '190px'] }">
			<ListHeader v-if="!viewport.phone">
				<ListHeaderCell>{{ t('announcements.col_title') }}</ListHeaderCell>
				<ListHeaderCell class="max-md:hidden">{{ t('announcements.col_audience') }}</ListHeaderCell>
				<ListHeaderCell class="max-md:hidden">{{ t('announcements.col_read') }}</ListHeaderCell>
				<ListHeaderCell class="max-md:hidden">{{ t('announcements.col_published') }}</ListHeaderCell>
			</ListHeader>
			<ListRows :items="rows" v-slot="{ item: a }">
				<ListRow class="py-2.5" @click="openDetail(a)">
					<ListCell class="flex-col !items-start gap-0.5">
						<span class="flex w-full items-center gap-2">
							<span class="min-w-0 flex-1 truncate text-base-medium text-ink-gray-8">{{ a.title }}</span>
							<span class="flex-none text-sm text-ink-gray-5 md:hidden">{{ listWhen(a.created_at, session.tz) }}</span>
						</span>
						<span class="w-full truncate text-sm text-ink-gray-5">{{ a.body }}</span>
						<span class="flex w-full items-center gap-1.5 text-sm text-ink-gray-5 md:hidden">
							<Icon :name="a.location_id ? 'building' : 'users'" :size="12" class="flex-none" />
							<span class="truncate">{{ a.location_name ?? t('announcements.all_employees') }} · {{ t('announcements.reads_title', { n: a.read_count, total: a.audience }) }}</span>
						</span>
					</ListCell>
					<ListCell class="gap-2 text-base text-ink-gray-7 max-md:hidden">
						<Icon :name="a.location_id ? 'building' : 'users'" :size="14" class="flex-none text-ink-gray-5" />
						<span class="truncate">{{ a.location_name ?? t('announcements.all_employees') }}</span>
					</ListCell>
					<ListCell class="text-base text-ink-gray-7 max-md:hidden">{{ t('announcements.read_of', { n: a.read_count, total: a.audience }) }}</ListCell>
					<ListCell class="text-base text-ink-gray-5 max-md:hidden">
						<span class="truncate">{{ listWhen(a.created_at, session.tz) }} · {{ firstName(a.author_name) }}</span>
					</ListCell>
				</ListRow>
			</ListRows>
		</List>
		<template v-if="count" #footer>{{ t(`ui2_home.count_${tab}`, { n: count }) }}</template>
	</ListPage>

	<WritePanel v-model:open="writeOpen" :locations="locations" @published="reload" />
	<DetailDialog v-model:open="detailOpen" :item="selected" @deleted="reload" />
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useRoute } from 'vue-router';
import { Button, TabButtons } from 'frappe-ui';
import { List, ListCell, ListHeader, ListHeaderCell, ListRow, ListRows } from 'frappe-ui/list';
import DetailDialog from '#lib/announcements/DetailDialog.vue';
import type { Announcement } from '#lib/announcements/types.js';
import { firstName, listWhen } from '#lib/announcements/when.js';
import WritePanel from '#lib/announcements/WritePanel.vue';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon, type IconName } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import { ListPage } from '#lib/layout/index.js';
import PolicyTab from '#lib/policies/PolicyTab.vue';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import PageHeader from '#lib/shell/PageHeader.vue';
import SurveyTab from '#lib/surveys/SurveyTab.vue';
import { viewport } from '#lib/viewport.js';

type Location = { id: number; name: string; employee_count: number };
type Tab = 'announcements' | 'policies' | 'surveys';

const TABS: Tab[] = ['announcements', 'policies', 'surveys'];
const LEAD: Record<Tab, string> = { announcements: 'announcements.lead', policies: 'policies.lead', surveys: 'surveys.lead' };
const WRITE: Record<Tab, { label: string; icon: IconName }> = {
	announcements: { label: 'announcements.write', icon: 'edit' },
	policies: { label: 'policies.write', icon: 'edit' },
	surveys: { label: 'surveys.create', icon: 'plus' }
};

const route = useRoute();
const tab = computed<Tab>(() => TABS.find((x) => x === route.query.tab) ?? 'announcements');
const tabOptions = computed(() =>
	TABS.map((k) => ({ value: k, label: t(`announcements.tab_${k}`), route: k === 'announcements' ? '/announcements' : `/announcements?tab=${k}` }))
);

const { data, error, reload } = useGet<{ rows: Announcement[] }>('/announcements');
const rows = computed(() => data.value?.rows ?? null);
const locationsData = useGet<Location[]>('/locations').data;
const locations = computed(() => locationsData.value ?? []);

const tabCount = ref<number>();
const count = computed(() => (tab.value === 'announcements' ? rows.value?.length : tabCount.value));

const writeOpen = ref(false);
const policyWrite = ref(false);
const surveyWrite = ref(false);
const detailOpen = ref(false);
const selected = ref<Announcement | null>(null);

function openWrite() {
	if (tab.value === 'policies') policyWrite.value = true;
	else if (tab.value === 'surveys') surveyWrite.value = true;
	else writeOpen.value = true;
}

function openDetail(a: Announcement) {
	selected.value = a;
	detailOpen.value = true;
}
</script>
