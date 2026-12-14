<!--
  Employee: new request. Without `?kind=` it shows the type choice (09.16); with
  `?kind=leave|permit|overtime|reimbursement` the form (09.17–09.20).
  `?from=<id>` prefills from an earlier request ("request again with another date").
-->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { get, upload, ApiError } from '#lib/api/client.js';
	import { Button } from '#lib/components/index.js';
	import { isoDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import RequestFields from '#lib/requests/RequestFields.svelte';
	import TypePicker from '#lib/requests/TypePicker.svelte';
	import { draftComplete, draftFields, emptyDraft, formBalance } from '#lib/requests/logic.js';
	import { KINDS, type Balance, type Category, type Draft, type FormKind, type LeaveType, type Preview, type RequestRow } from '#lib/requests/types.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	const kindParam = $derived(page.url.searchParams.get('kind'));
	const kind = $derived<FormKind | null>(KINDS.includes(kindParam as FormKind) ? (kindParam as FormKind) : null);
	const fromId = $derived(Number(page.url.searchParams.get('from')) || null);

	let leaveTypes = $state<LeaveType[]>([]);
	let categories = $state<Category[]>([]);
	let balance = $state<Balance | null>(null);
	let loaded = $state(false);
	let loadError = $state('');
	let draft = $state<Draft | null>(null);
	let preview = $state<Preview | null>(null);
	let error = $state<ApiError | null>(null);
	let busy = $state(false);

	async function load() {
		loadError = '';
		try {
			const [lts, cats, bal] = await Promise.all([
				get<LeaveType[]>('/leave-types'),
				get<Category[]>('/reimbursement-categories'),
				get<{ balance: Balance }>('/me/leave-balance')
			]);
			leaveTypes = lts;
			categories = cats;
			balance = bal.balance;
			loaded = true;
		} catch (e) {
			loadError = tError(e instanceof ApiError ? e.code : null);
		}
	}
	load();

	// New draft whenever the kind (or the request to copy) changes.
	let draftSeq = 0;
	$effect(() => {
		const k = kind;
		const from = fromId;
		error = null;
		if (!k) {
			draft = null;
			return;
		}
		const d = emptyDraft(k, isoDate(new Date(), session.tz));
		const n = ++draftSeq;
		draft = d;
		if (from) {
			get<RequestRow>(`/requests/${from}`)
				.then((r) => {
					if (n !== draftSeq || r.kind !== k) return;
					draft = { ...d, leave_type_id: r.leave_type_id, category_id: r.category_id, amount: r.amount ?? 0, reason: r.reason };
				})
				.catch(() => {});
		}
	});

	const generalError = $derived(error && (!error.field || error.field === 'kind') ? tError(error.code) : '');

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (!draft) return;
		busy = true;
		error = null;
		try {
			const r = await upload<{ id: number }>('/me/requests', draftFields(draft));
			goto(`/me/requests/new/sent?id=${r.id}`, { replace: true });
		} catch (err) {
			error = err instanceof ApiError ? err : new ApiError(0, 'unknown');
		} finally {
			busy = false;
		}
	}
</script>

<PageHeader title={kind ? t(`requests.form.title_${kind}`) : t('requests.pick.title')} back="/me/requests" close={!!kind} bell={false} />

{#if !kind}
	<div class="content">
		<TypePicker left={balance ? formBalance(balance, 0).before : null} />
	</div>
{:else if loadError}
	<div class="content">
		<p class="field-error" role="alert">{loadError}</p>
		<div><Button variant="secondary" size="md" onclick={load}>{t('common.retry')}</Button></div>
	</div>
{:else if !loaded || !draft}
	<div class="content"><p class="hint">{t('common.loading')}</p></div>
{:else}
	<form class="content form" onsubmit={submit}>
		<RequestFields bind:draft bind:preview {leaveTypes} {categories} {error} uid="me" />
		{#if generalError}<p class="field-error" role="alert">{generalError}</p>{/if}
		<span class="spacer"></span>
		<Button size="lg" full type="submit" disabled={busy || !draftComplete(draft, { receiptRequired: true })}>{t('requests.form.submit')}</Button>
	</form>
{/if}

<style>
	.form {
		flex: 1;
		gap: 16px;
	}
</style>
