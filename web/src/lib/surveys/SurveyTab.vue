<!-- Announcements · Surveys tab: list and the builder panel (drafts open in the builder, others go to results). -->
<template>
	<div v-if="error" class="p-4 md:p-5"><LoadError :code="error" @retry="reload" /></div>
	<p v-else-if="!rows" class="px-4 py-10 text-center text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<Empty v-else-if="!rows.length" icon="message" :title="t('surveys.empty_title')" :text="t('surveys.empty_text')">
		<Button variant="solid" :label="t('surveys.create')" @click="writeOpen = true">
			<template #prefix><Icon name="plus" :size="14" /></template>
		</Button>
	</Empty>
	<List v-else class="list-row-px-4 md:list-row-px-5" :columns="{ base: ['minmax(0,1fr)', 'auto'], md: ['minmax(0,1fr)', '170px', '130px', '190px'] }">
		<ListHeader v-if="!viewport.phone">
			<ListHeaderCell>{{ t('surveys.col_title') }}</ListHeaderCell>
			<ListHeaderCell class="max-md:hidden">{{ t('surveys.col_audience') }}</ListHeaderCell>
			<ListHeaderCell class="max-md:hidden">{{ t('surveys.col_answers') }}</ListHeaderCell>
			<ListHeaderCell>{{ t('surveys.col_status') }}</ListHeaderCell>
		</ListHeader>
		<ListRows :items="rows" v-slot="{ item: s }">
			<ListRow class="py-2.5" @click="openRow(s)">
				<ListCell class="flex-col !items-start gap-0.5">
					<span class="w-full truncate text-base-medium text-ink-gray-8">{{ s.title }}</span>
					<span class="w-full truncate text-sm text-ink-gray-5">{{ t('surveys.meta', { n: s.question_count }) }} · {{ t(s.anonymous ? 'surveys.anonymous' : 'surveys.named') }}</span>
					<span class="w-full truncate text-sm text-ink-gray-5 md:hidden">
						{{ s.location_name ?? t('policies.everyone') }}<template v-if="s.status !== 'draft'"> · {{ t('surveys.answered_of', { n: s.answered, total: s.audience }) }}</template>
					</span>
				</ListCell>
				<ListCell class="gap-2 text-base text-ink-gray-7 max-md:hidden">
					<Icon :name="s.location_id ? 'building' : 'users'" :size="14" class="flex-none text-ink-gray-5" />
					<span class="truncate">{{ s.location_name ?? t('policies.everyone') }}</span>
				</ListCell>
				<ListCell class="text-base text-ink-gray-7 max-md:hidden">{{ s.status === 'draft' ? '–' : t('policies.acked_of', { n: s.answered, total: s.audience }) }}</ListCell>
				<ListCell><StatusBadge :tone="TONE[s.status]" :label="statusLabel(s)" /></ListCell>
			</ListRow>
		</ListRows>
	</List>

	<Modal v-model:open="writeOpen" size="2xl" :title="t(editId ? 'surveys.edit_title' : 'surveys.create')">
		<div v-if="draft" class="flex flex-col gap-4">
			<TextInput v-model="draft.title" :label="t('surveys.f_title')" maxlength="120" :error="fieldError('title')" />
			<div class="flex flex-col gap-2">
				<span class="text-xs text-ink-gray-5">{{ t('surveys.questions', { n: draft.questions.length }) }}</span>
				<div v-for="(q, i) in draft.questions" :key="i" class="flex flex-col gap-2 rounded border border-outline-gray-2 p-3">
					<div class="flex flex-wrap items-center gap-2">
						<span class="font-mono text-sm tabular-nums text-ink-gray-5">{{ i + 1 }}</span>
						<Select v-model="q.kind" class="w-40" size="sm" :aria-label="t('surveys.q_kind')" :options="kindOptions" :empty-text="t('common.no_results')" />
						<Checkbox v-model="q.required" size="sm" :label="t('surveys.required')" />
						<span class="flex-1" />
						<Button variant="ghost" size="sm" :aria-label="t('surveys.move_up')" :disabled="i === 0" @click="move(i, -1)">
							<template #icon><Icon name="arrowUp" :size="14" /></template>
						</Button>
						<Button variant="ghost" size="sm" :aria-label="t('surveys.move_down')" :disabled="i === draft.questions.length - 1" @click="move(i, 1)">
							<template #icon><Icon name="arrowDown" :size="14" /></template>
						</Button>
						<Button variant="ghost" size="sm" :aria-label="t('common.delete')" :disabled="draft.questions.length === 1" @click="draft.questions.splice(i, 1)">
							<template #icon><Icon name="trash" :size="14" /></template>
						</Button>
					</div>
					<TextInput v-model="q.prompt" maxlength="300" :placeholder="t('surveys.q_prompt')" :aria-label="t('surveys.q_prompt')" />
					<Textarea v-if="q.kind === 'choice'" v-model="q.options" :rows="3" :placeholder="t('surveys.q_options')" :aria-label="t('surveys.q_options')" />
					<span v-else-if="q.kind === 'scale'" class="text-sm text-ink-gray-5">{{ t('surveys.scale_hint') }}</span>
				</div>
				<Button class="self-start" :label="t('surveys.add_question')" @click="addQuestion">
					<template #prefix><Icon name="plus" :size="14" /></template>
				</Button>
			</div>
			<Select v-model="draft.location_id" :label="t('surveys.col_audience')" :options="audienceOptions" :placeholder="t('policies.everyone')" :empty-text="t('common.no_results')" />
			<Checkbox v-model="draft.anonymous" :label="t('surveys.anonymous')" :description="t('surveys.anonymous_hint')" />
			<TextInput v-model="draft.closes_on" type="date" :label="`${t('surveys.closes_on')} ${t('common.optional')}`" :description="t('surveys.closes_hint')" :error="fieldError('closes_on')" />
			<ErrorMessage v-if="formError && !['title', 'closes_on'].includes(formError.field ?? '')" :message="tError(formError.code)" />
		</div>
		<template #actions>
			<div class="flex justify-end gap-2">
				<Button :label="t('surveys.save_draft')" :disabled="busy" @click="save(false)" />
				<Button variant="solid" :label="t('surveys.publish')" :loading="busy" @click="save(true)">
					<template #prefix><Icon name="send" :size="14" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch, watchEffect } from 'vue';
import { useRouter } from 'vue-router';
import { Button, Checkbox, ErrorMessage, Select, TextInput, Textarea } from 'frappe-ui';
import { List, ListCell, ListHeader, ListHeaderCell, ListRow, ListRows } from 'frappe-ui/list';
import { ApiError, get, post, put } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon, Modal, StatusBadge, toast, type BadgeTone } from '#lib/components/index.js';
import { formatDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import LoadError from '#lib/settings/LoadError.vue';
import { viewport } from '#lib/viewport.js';
import { toBody } from './logic.js';
import type { AdminSurvey, Draft, QuestionKind, SurveyDetail } from './types.js';

const writeOpen = defineModel<boolean>('writeOpen', { default: false });
const count = defineModel<number | undefined>('count');
const props = defineProps<{ locations: { id: number; name: string }[] }>();
const router = useRouter();

const { data: rows, error, reload } = useGet<AdminSurvey[]>('/surveys');
watchEffect(() => (count.value = rows.value?.length));
const draft = ref<Draft | null>(null);
const editId = ref<number | null>(null);
const formError = ref<ApiError | null>(null);
const busy = ref(false);

const TONE: Record<AdminSurvey['status'], BadgeTone> = { draft: 'gray', open: 'blue', closed: 'green' };
const KINDS: QuestionKind[] = ['choice', 'text', 'scale'];
const kindOptions = computed(() => KINDS.map((k) => ({ label: t(`surveys.kind_${k}`), value: k })));
const audienceOptions = computed(() => [{ label: t('policies.everyone'), value: '' }, ...props.locations.map((l) => ({ label: l.name, value: String(l.id) }))]);
const fieldError = (f: string) => (formError.value?.field === f ? tError(formError.value.code) : undefined);

const blank = (): Draft => ({ title: '', description: '', location_id: '', anonymous: false, closes_on: '', questions: [{ kind: 'choice', prompt: '', options: '', required: true }] });

watch(writeOpen, (o) => {
	if (o && !draft.value) {
		draft.value = blank();
		editId.value = null;
	}
	if (!o) draft.value = null;
	formError.value = null;
});

async function openRow(s: AdminSurvey) {
	if (s.status !== 'draft') return router.push(`/announcements/surveys/${s.id}`);
	try {
		const d = await get<SurveyDetail<AdminSurvey>>(`/surveys/${s.id}`);
		draft.value = {
			title: d.title,
			description: d.description,
			location_id: d.location_id ? String(d.location_id) : '',
			anonymous: d.anonymous,
			closes_on: d.closes_on ?? '',
			questions: d.questions.map((q) => ({ kind: q.kind, prompt: q.prompt, options: q.options.join('\n'), required: q.required }))
		};
		editId.value = s.id;
		writeOpen.value = true;
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
	}
}

function addQuestion() {
	draft.value?.questions.push({ kind: 'text', prompt: '', options: '', required: true });
}

function move(i: number, by: number) {
	const q = draft.value?.questions;
	const j = i + by;
	if (!q || j < 0 || j >= q.length) return;
	[q[i], q[j]] = [q[j], q[i]];
}

async function save(publish: boolean) {
	if (!draft.value) return;
	busy.value = true;
	formError.value = null;
	try {
		let id = editId.value;
		if (id) await put(`/surveys/${id}`, toBody(draft.value));
		else id = (await post<{ id: number }>('/surveys', toBody(draft.value))).id;
		if (publish) await post(`/surveys/${id}/open`, {});
		toast.show(t(publish ? 'surveys.opened' : 'surveys.saved'));
		writeOpen.value = false;
		reload();
	} catch (err) {
		formError.value = err instanceof ApiError ? err : new ApiError(0, 'unknown');
	} finally {
		busy.value = false;
	}
}

function statusLabel(s: AdminSurvey) {
	if (s.status === 'open' && s.closes_on) return t('surveys.status_open_until', { date: formatDate(s.closes_on, { year: false }) });
	return t(`surveys.status_${s.status}`);
}
</script>
