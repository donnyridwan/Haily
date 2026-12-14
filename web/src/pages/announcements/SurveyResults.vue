<!-- Survey results: bars for choices and scales, answers for text (anonymous: totals only), who has not answered. -->
<template>
	<PageHeader :title="res?.survey.title ?? t('announcements.tab_surveys')" back="/announcements?tab=surveys" :crumb="t('announcements.title')" />
	<div v-if="error" class="p-4 md:p-6"><LoadError :code="error" @retry="reload" /></div>
	<p v-else-if="!res" class="p-4 text-p-sm text-ink-gray-5 md:p-6">{{ t('common.loading') }}</p>
	<DetailPage v-else>
		<div class="flex flex-col gap-1.5 border-b border-outline-gray-1 px-4 py-4 md:px-6 md:py-5">
			<div class="flex flex-wrap items-center gap-2">
				<h2 class="min-w-0 text-xl font-semibold text-ink-gray-9">{{ res.survey.title }}</h2>
				<StatusBadge :tone="res.survey.status === 'open' ? 'blue' : 'green'" :label="t(`surveys.status_${res.survey.status}`)" />
			</div>
			<p v-if="res.survey.description" class="text-p-base text-ink-gray-7">{{ res.survey.description }}</p>
		</div>
		<section v-for="(q, i) in res.questions" :key="q.id" class="flex flex-col gap-2.5 border-b border-outline-gray-1 px-4 py-4 last:border-b-0 md:px-6 md:py-5">
			<h3 class="text-base-medium text-ink-gray-8">
				{{ i + 1 }}. {{ q.prompt }} <span class="text-sm font-normal text-ink-gray-5">· {{ t('surveys.answers_n', { n: q.count }) }}</span>
			</h3>
			<p v-if="q.kind === 'scale' && q.average != null" class="flex items-baseline gap-1.5">
				<span class="text-3xl font-semibold text-ink-gray-8">{{ q.average.toLocaleString(i18n.locale) }}</span>
				<span class="text-sm text-ink-gray-5">{{ t('surveys.average') }}</span>
			</p>
			<template v-if="q.tally">
				<div v-for="[label, n] in q.tally" :key="label" class="flex max-w-xl items-center gap-2.5">
					<span class="w-24 truncate text-sm text-ink-gray-7">{{ label }}</span>
					<span class="h-1.5 flex-1 overflow-hidden rounded-full bg-surface-gray-2">
						<span class="block h-full rounded-full bg-surface-gray-7" :style="{ width: `${(n / max(q.tally)) * 100}%` }" />
					</span>
					<span class="w-6 text-right text-sm tabular-nums text-ink-gray-5">{{ n }}</span>
				</div>
			</template>
			<ul v-else-if="q.answers" class="divide-y divide-outline-gray-1">
				<li v-for="(a, j) in q.answers" :key="j" class="flex gap-4 py-2 text-base text-ink-gray-8 max-md:flex-col max-md:gap-0.5">
					<span v-if="a.name" class="w-40 flex-none text-ink-gray-5">{{ a.name }}</span>
					<span class="min-w-0 break-words">{{ a.value }}</span>
				</li>
			</ul>
			<p v-else-if="q.kind === 'text'" class="text-p-sm text-ink-gray-5">{{ t('surveys.anon_text_hidden') }}</p>
		</section>

		<template #side>
			<div class="flex flex-wrap gap-2 border-b border-outline-gray-1 px-5 py-3">
				<Button :href="`/api/v1/surveys/${id}/export`" download target="_self" :label="t('surveys.download')">
					<template #prefix><Icon name="download" :size="14" /></template>
				</Button>
				<Button v-if="res.survey.status === 'open'" variant="solid" :label="t('surveys.close')" @click="close">
					<template #prefix><Icon name="lock" :size="14" /></template>
				</Button>
			</div>
			<SideSection :title="t('ui2_home.details')">
				<Fields :items="facts" />
			</SideSection>
			<SideSection v-if="res.pending?.length" :title="t('ui2_home.not_answered', { n: res.pending.length })">
				<ul class="flex flex-col gap-1.5 text-base text-ink-gray-8">
					<li v-for="p in res.pending" :key="p.name">{{ p.name }}</li>
				</ul>
			</SideSection>
		</template>
	</DetailPage>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { useRoute } from 'vue-router';
import { Button } from 'frappe-ui';
import { ApiError, post } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Icon, StatusBadge, toast } from '#lib/components/index.js';
import { formatDate } from '#lib/format.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { DetailPage, Fields, SideSection } from '#lib/layout/index.js';
import LoadError from '#lib/settings/LoadError.vue';
import PageHeader from '#lib/shell/PageHeader.vue';
import type { Results } from '#lib/surveys/types.js';

const route = useRoute();
const id = computed(() => Number(route.params.id));
const { data: res, error, reload } = useGet<Results>(() => `/surveys/${id.value}/results`);

async function close() {
	try {
		await post(`/surveys/${id.value}/close`, {});
		toast.show(t('surveys.closed_toast'));
		reload();
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
	}
}

const facts = computed(() => {
	const r = res.value;
	if (!r) return [];
	return [
		{ label: t('common.status'), value: t(`surveys.status_${r.survey.status}`) },
		{ label: t('surveys.col_audience'), value: r.survey.location_name ?? t('policies.everyone') },
		{ label: t('surveys.col_answers'), value: t('surveys.answered_of', { n: r.answered, total: r.audience }) },
		{ label: t('ui2_home.respondents'), value: t(r.survey.anonymous ? 'surveys.anonymous' : 'surveys.named') },
		{ label: t('surveys.closes_on'), value: r.survey.closes_on ? formatDate(r.survey.closes_on) : null }
	];
});

const max = (tally: [string, number][]) => Math.max(1, ...tally.map((x) => x[1]));
</script>
