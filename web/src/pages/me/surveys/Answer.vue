<!-- Employee · answer a survey: choices and 1–5 scales as tab buttons, short text. -->
<template>
	<PageHeader :title="s?.title ?? t('announcements.tab_surveys')" back="/me" close :bell="false" />
	<Page size="narrow" class="min-h-full">
		<template v-if="error || !s || s.answered">
			<ErrorMessage v-if="error" :message="tError(error)" />
			<p v-else-if="!s" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
			<Alert v-else theme="blue" :title="t('surveys.already')" />
		</template>
		<form v-else class="flex flex-1 flex-col gap-5" @submit.prevent="submit">
			<p class="text-sm text-ink-gray-5">
				{{ [t('surveys.meta', { n: s.questions.length }), t(s.anonymous ? 'surveys.my_anonymous' : 'surveys.my_named'), s.closes_on ? t('surveys.closes_at', { date: formatDate(s.closes_on, { year: false }) }) : ''].filter(Boolean).join(' · ') }}
			</p>
			<p v-if="s.description" class="text-p-base text-ink-gray-7">{{ s.description }}</p>
			<ol class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
				<li v-for="(q, i) in s.questions" :key="q.id" class="flex flex-col gap-2 py-4">
					<span :id="`q-${q.id}`" class="text-base-medium text-ink-gray-8">
						{{ i + 1 }}. {{ q.prompt }} <span v-if="!q.required" class="font-normal text-ink-gray-5">{{ t('common.optional') }}</span>
					</span>
					<TextInput v-if="q.kind === 'text'" v-model="answers[q.id]" maxlength="300" :aria-labelledby="`q-${q.id}`" />
					<template v-else>
						<TabButtons class="max-w-full overflow-x-auto" :aria-labelledby="`q-${q.id}`" :options="(q.kind === 'scale' ? SCALE : q.options).map((o) => ({ value: o, label: o }))" :model-value="answers[q.id] ?? ''" @update:model-value="(v) => (answers[q.id] = String(v))" />
						<span v-if="q.kind === 'scale'" class="text-sm text-ink-gray-5">{{ t('surveys.scale_hint') }}</span>
					</template>
				</li>
			</ol>
			<span class="flex-1 md:hidden"></span>
			<Button variant="solid" size="lg" type="submit" class="w-full md:w-auto md:self-start" :loading="busy" :disabled="missing.length > 0" :label="t('surveys.send')" />
		</form>
	</Page>
</template>

<script setup lang="ts">
import { computed, ref, watchEffect } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { Alert, Button, ErrorMessage, TabButtons, TextInput } from 'frappe-ui';
import { ApiError, post } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { toast } from '#lib/components/index.js';
import { formatDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import { notifications } from '#lib/shell/notifications.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { missingRequired } from '#lib/surveys/logic.js';
import type { MySurvey, SurveyDetail } from '#lib/surveys/types.js';

const SCALE = ['1', '2', '3', '4', '5'];
const route = useRoute();
const router = useRouter();
// `mine=1`: an admin who is also an employee answers as themselves.
const { data: s, error } = useGet<SurveyDetail<MySurvey>>(() => `/surveys/${route.params.id}?mine=1`);
const answers = ref<Record<number, string>>({});
const busy = ref(false);
const missing = computed(() => (s.value ? missingRequired(s.value.questions, answers.value) : []));

watchEffect(() => {
	const link = `/me/surveys/${route.params.id}`;
	const ids = notifications.rows.filter((n) => !n.read_at && n.link === link).map((n) => n.id);
	if (ids.length) notifications.read(ids);
});

async function submit() {
	busy.value = true;
	try {
		await post(`/surveys/${route.params.id}/responses`, { answers: Object.entries(answers.value).map(([q, v]) => ({ question_id: Number(q), value: v })) });
		toast.show(t('surveys.thanks'));
		router.replace('/me');
	} catch (err) {
		toast.show(tError(err instanceof ApiError ? err.code : null), 'error');
	} finally {
		busy.value = false;
	}
}
</script>
