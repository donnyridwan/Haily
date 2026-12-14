<!--
  Employee: new request. Without `?kind=` it shows the type choice (09.16); with
  `?kind=leave|permit|overtime|reimbursement` the form (09.17–09.20).
  `?from=<id>` prefills from an earlier request ("request again with another date").
-->
<template>
	<PageHeader :title="kind ? t(`requests.form.title_${kind}`) : t('requests.pick.title')" back="/me/requests" :close="!!kind" :bell="false" />
	<Page size="narrow" class="min-h-full">
		<TypePicker v-if="!kind" :left="balance ? formBalance(balance, 0).before : null" />
		<div v-else-if="loadError" class="flex flex-col items-start gap-3">
			<ErrorMessage :message="tError(loadError)" />
			<Button variant="subtle" @click="load">{{ t('common.retry') }}</Button>
		</div>
		<p v-else-if="!loaded || !draft" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<form v-else class="flex flex-1 flex-col gap-4" @submit.prevent="submit">
			<RequestFields v-model:draft="draft" v-model:preview="preview" :leave-types="leaveTypes" :categories="categories" :error="error" uid="me" />
			<ErrorMessage :message="generalError" />
			<span class="flex-1" />
			<Button variant="solid" size="lg" class="w-full md:w-auto md:self-start" type="submit" :loading="busy" :disabled="!draftComplete(draft, { receiptRequired: true })">{{ t('requests.form.submit') }}</Button>
		</form>
	</Page>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { Button, ErrorMessage } from 'frappe-ui';
import { get, upload, ApiError } from '#lib/api/client.js';
import { isoDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import RequestFields from '#lib/requests/RequestFields.vue';
import TypePicker from '#lib/requests/TypePicker.vue';
import { draftComplete, draftFields, emptyDraft, formBalance } from '#lib/requests/logic.js';
import { KINDS, type Balance, type Category, type Draft, type FormKind, type LeaveType, type Preview, type RequestRow } from '#lib/requests/types.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const route = useRoute();
const router = useRouter();
const kind = computed<FormKind | null>(() => (KINDS.includes(route.query.kind as FormKind) ? (route.query.kind as FormKind) : null));
const fromId = computed(() => Number(route.query.from) || null);

const leaveTypes = ref<LeaveType[]>([]);
const categories = ref<Category[]>([]);
const balance = ref<Balance | null>(null);
const loaded = ref(false);
const loadError = ref<string | null>(null);
const draft = ref<Draft | null>(null);
const preview = ref<Preview | null>(null);
const error = ref<ApiError | null>(null);
const busy = ref(false);

async function load() {
	loadError.value = null;
	try {
		const [lts, cats, bal] = await Promise.all([
			get<LeaveType[]>('/leave-types'),
			get<Category[]>('/reimbursement-categories'),
			get<{ balance: Balance }>('/me/leave-balance')
		]);
		leaveTypes.value = lts;
		categories.value = cats;
		balance.value = bal.balance;
		loaded.value = true;
	} catch (e) {
		loadError.value = e instanceof ApiError ? e.code : 'unknown';
	}
}
load();

// New draft whenever the kind (or the request to copy) changes.
let draftSeq = 0;
watch(
	[kind, fromId],
	([k, from]) => {
		error.value = null;
		if (!k) {
			draft.value = null;
			return;
		}
		const d = emptyDraft(k, isoDate(new Date(), session.tz));
		const n = ++draftSeq;
		draft.value = d;
		if (from) {
			get<RequestRow>(`/requests/${from}`)
				.then((r) => {
					if (n !== draftSeq || r.kind !== k) return;
					draft.value = { ...d, leave_type_id: r.leave_type_id, category_id: r.category_id, amount: r.amount ?? 0, reason: r.reason };
				})
				.catch(() => {});
		}
	},
	{ immediate: true }
);

const generalError = computed(() => (error.value && (!error.value.field || error.value.field === 'kind') ? tError(error.value.code) : ''));

async function submit() {
	if (!draft.value) return;
	busy.value = true;
	error.value = null;
	try {
		const r = await upload<{ id: number }>('/me/requests', draftFields(draft.value));
		router.replace(`/me/requests/new/sent?id=${r.id}`);
	} catch (err) {
		error.value = err instanceof ApiError ? err : new ApiError(0, 'unknown');
	} finally {
		busy.value = false;
	}
}
</script>
