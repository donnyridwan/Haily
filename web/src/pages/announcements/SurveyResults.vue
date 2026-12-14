<!-- Survey results: bars for choices and scales, answers for text (anonymous: totals only), who has not answered. -->
<template>
	<PageHeader :title="res?.survey.title ?? t('announcements.tab_surveys')" back="/announcements?tab=surveys" :crumb="t('announcements.title')">
		<Button :href="`/api/v1/surveys/${id}/export`" download target="_self" :aria-label="t('surveys.download')" :label="viewport.phone ? undefined : t('surveys.download')">
			<template v-if="viewport.phone" #icon><Icon name="download" :size="16" /></template>
			<template v-else #prefix><Icon name="download" :size="14" /></template>
		</Button>
		<Button v-if="res?.survey.status === 'open'" variant="solid" :aria-label="t('surveys.close')" :label="viewport.phone ? undefined : t('surveys.close')" @click="close">
			<template v-if="viewport.phone" #icon><Icon name="lock" :size="16" /></template>
			<template v-else #prefix><Icon name="lock" :size="14" /></template>
		</Button>
	</PageHeader>
	<div class="flex flex-col gap-4 p-4 md:p-6">
		<LoadError v-if="error" :code="error" @retry="reload" />
		<p v-else-if="!res" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<template v-else>
			<div class="flex flex-wrap items-center gap-2 text-base text-ink-gray-7">
				<StatusBadge :tone="res.survey.status === 'open' ? 'blue' : 'green'" :label="t(`surveys.status_${res.survey.status}`)" />
				<span>
					{{ t('surveys.answered_of', { n: res.answered, total: res.audience }) }} · {{ t(res.survey.anonymous ? 'surveys.anonymous' : 'surveys.named') }}
					<template v-if="res.survey.closes_on"> · {{ t('surveys.closes_at', { date: formatDate(res.survey.closes_on) }) }}</template>
				</span>
			</div>
			<div class="grid items-start gap-4 lg:grid-cols-2">
				<section v-for="(q, i) in res.questions" :key="q.id" class="flex flex-col gap-2.5 rounded-lg border border-outline-gray-2 bg-surface-base p-4">
					<h2 class="text-base-medium text-ink-gray-8">
						{{ i + 1 }}. {{ q.prompt }} <span class="text-sm font-normal text-ink-gray-5">· {{ t('surveys.answers_n', { n: q.count }) }}</span>
					</h2>
					<p v-if="q.kind === 'scale' && q.average != null" class="flex items-baseline gap-1.5">
						<span class="text-6xl font-semibold text-ink-gray-8">{{ q.average.toLocaleString(i18n.locale) }}</span>
						<span class="text-sm text-ink-gray-5">{{ t('surveys.average') }}</span>
					</p>
					<template v-if="q.tally">
						<div v-for="[label, n] in q.tally" :key="label" class="flex items-center gap-2.5">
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
			</div>
			<p v-if="res.pending?.length" class="flex items-start gap-1.5 text-p-sm text-ink-gray-5">
				<Icon name="clock" :size="13" class="mt-0.5 flex-none" />{{ t('surveys.pending', { names: res.pending.map((p) => p.name).join(', ') }) }}
			</p>
		</template>
	</div>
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
import LoadError from '#lib/settings/LoadError.vue';
import PageHeader from '#lib/shell/PageHeader.vue';
import type { Results } from '#lib/surveys/types.js';
import { viewport } from '#lib/viewport.js';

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

const max = (tally: [string, number][]) => Math.max(1, ...tally.map((x) => x[1]));
</script>
