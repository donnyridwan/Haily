<!--
  Fields of a request form for one kind (09.17–09.20, also used in the admin panel 05.5).
  Asks the server for a preview (work days, balance, over-quota) as the dates change.
-->
<script lang="ts">
	import { onDestroy } from 'svelte';
	import { upload, ApiError } from '#lib/api/client.js';
	import { DateInput, Icon, MoneyInput, TimeInput } from '#lib/components/index.js';
	import { formatDuration, parseHM } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import Segments from './Segments.svelte';
	import { categoryLabel, draftFields, fileSize, formBalance, leaveTypeLabel, overtimeMinutes, previewReady, signed } from './logic.js';
	import type { Category, Draft, LeaveType, Preview } from './types.js';

	let {
		draft = $bindable(),
		leaveTypes,
		categories,
		employeeId = null,
		forEmployee = false,
		error = null,
		preview = $bindable(null),
		uid = 'rq',
		employeeName = ''
	}: {
		draft: Draft;
		leaveTypes: LeaveType[];
		categories: Category[];
		/** Admin filing for someone: the preview uses this employee. */
		employeeId?: number | null;
		/** Admin form: no preview until an employee is chosen. */
		forEmployee?: boolean;
		/** Error from the last submit, shown next to its field. */
		error?: ApiError | null;
		preview?: Preview | null;
		uid?: string;
		/** For the over-quota warning in the admin panel. */
		employeeName?: string;
	} = $props();

	const types = $derived(
		leaveTypes.filter((lt) => lt.active && (draft.kind === 'leave' ? lt.category === 'leave' : lt.category !== 'leave'))
	);
	const activeCategories = $derived(categories.filter((c) => c.active));
	const type = $derived(leaveTypes.find((lt) => lt.id === draft.leave_type_id));

	// Pick the first type/category when the kind changes or the current one does not fit.
	$effect(() => {
		if ((draft.kind === 'leave' || draft.kind === 'permit') && types.length && !types.some((lt) => lt.id === draft.leave_type_id)) {
			draft.leave_type_id = types[0].id;
		}
		if (draft.kind === 'reimbursement' && activeCategories.length && !activeCategories.some((c) => c.id === draft.category_id)) {
			draft.category_id = activeCategories[0].id;
		}
	});
	// Keep the end date on or after the start date.
	$effect(() => {
		if (draft.start_date && (!draft.end_date || draft.end_date < draft.start_date)) draft.end_date = draft.start_date;
	});

	// ---- Preview ------------------------------------------------------------
	let previewError = $state<ApiError | null>(null);
	let seq = 0;
	let timer: ReturnType<typeof setTimeout> | undefined;
	$effect(() => {
		const ready = previewReady(draft) && (!forEmployee || !!employeeId);
		const fields = draftFields(draft, { employee_id: employeeId, withFile: !!type?.needs_attachment });
		clearTimeout(timer);
		if (!ready) {
			preview = null;
			previewError = null;
			return;
		}
		const n = ++seq;
		timer = setTimeout(async () => {
			try {
				const p = await upload<Preview>('/requests/preview', fields);
				if (n === seq) {
					preview = p;
					previewError = null;
				}
			} catch (e) {
				if (n !== seq) return;
				preview = null;
				previewError = e instanceof ApiError && e.field !== 'file' ? e : null;
			}
		}, 250);
	});
	onDestroy(() => clearTimeout(timer));

	const shownError = $derived(error ?? previewError);
	const errFor = (...fields: string[]) => (shownError?.field && fields.includes(shownError.field) ? tError(shownError.code) : '');

	const deducts = $derived(draft.kind === 'leave' && !!type?.deducts_quota);
	const bal = $derived(preview?.balance && deducts ? formBalance(preview.balance, preview.days) : null);

	const otMinutes = $derived.by(() => {
		const s = parseHM(draft.start_time);
		const e = parseHM(draft.end_time);
		return s === null || e === null || s === e ? null : { mins: overtimeMinutes(s, e), overnight: e < s };
	});

	// ---- Attachment ---------------------------------------------------------
	let fileInput = $state<HTMLInputElement>();
	let fileUrl = $state<string | null>(null);
	$effect(() => {
		const f = draft.file;
		const url = f && f.type.startsWith('image/') ? URL.createObjectURL(f) : null;
		fileUrl = url;
		return () => {
			if (url) URL.revokeObjectURL(url);
		};
	});
	function pick(e: Event & { currentTarget: HTMLInputElement }) {
		const f = e.currentTarget.files?.[0];
		if (f) draft.file = f;
		e.currentTarget.value = '';
	}

	const fileLabel = $derived(
		draft.kind === 'reimbursement' ? t('requests.form.receipt') : type?.category === 'sick' ? t('requests.form.doctor_note') : t('common.attachment')
	);
	const reasonFirst = $derived(draft.kind === 'leave' || draft.kind === 'permit');
	const fileOptional = $derived(draft.kind !== 'reimbursement' && !type?.needs_attachment);
	/** Half-width date fields: "Sen, 22 Des" (Figma 09.17). */
	const SHORT = { weekday: true, year: false };
</script>

{#snippet fieldError(msg: string)}
	{#if msg}<span class="field-error" role="alert">{msg}</span>{/if}
{/snippet}

{#if draft.kind === 'leave' || draft.kind === 'permit'}
	<div class="field">
		<!-- Employee form (09.18) picks Sakit/Izin with segments; the admin dialog (05.5) uses a select. -->
		{#if draft.kind === 'permit' && !forEmployee && types.length > 1 && types.length <= 3}
			<span class="label" id="{uid}-type-label">{t('requests.form.type')}</span>
			<Segments
				label={t('requests.form.type')}
				options={types.map((lt) => ({ value: lt.id, label: leaveTypeLabel(lt.code, lt.name) }))}
				bind:value={draft.leave_type_id}
			/>
		{:else}
			<label class="label" for="{uid}-type">{draft.kind === 'leave' ? t('requests.form.leave_type') : t('requests.form.permit_type')}</label>
			<select id="{uid}-type" class="select" bind:value={draft.leave_type_id} aria-invalid={!!errFor('leave_type_id')}>
				{#each types as lt (lt.id)}
					<option value={lt.id}>{leaveTypeLabel(lt.code, lt.name)}</option>
				{/each}
			</select>
		{/if}
		{@render fieldError(errFor('leave_type_id'))}
	</div>
	<div class="two">
		<div class="field">
			<label class="label" for="{uid}-start">{t('requests.form.start')}</label>
			<DateInput display={SHORT} id="{uid}-start" bind:value={draft.start_date} invalid={!!errFor('start_date')} />
		</div>
		<div class="field">
			<label class="label" for="{uid}-end">{t('requests.form.end')}</label>
			<DateInput display={SHORT} id="{uid}-end" min={draft.start_date} bind:value={draft.end_date} invalid={!!errFor('end_date')} />
		</div>
	</div>
	{@render fieldError(errFor('start_date', 'end_date'))}
	{#if preview}
		<div class="summary" aria-live="polite">
			<span class="medium">{t('requests.work_days', { n: preview.days })}</span>
			{#if bal}<span class="muted small-13">{t('requests.form.left_after', { n: signed(bal.after) })}</span>{/if}
		</div>
		{#if preview.over_quota && bal}
			<div class="note" data-tone="yellow" role="status">
				<Icon name="triangle" size={15} />
				<span>
					{employeeName
						? t('requests.over_quota_admin', { name: employeeName, have: signed(bal.before), days: preview.days, after: signed(bal.after) })
						: t('requests.form.over_quota', { have: signed(bal.before), days: preview.days })}
				</span>
			</div>
		{/if}
	{/if}
{:else if draft.kind === 'overtime'}
	<div class="field">
		<label class="label" for="{uid}-date">{t('requests.form.date')}</label>
		<DateInput display={{ weekday: true }} id="{uid}-date" bind:value={draft.start_date} invalid={!!errFor('start_date')} />
		{@render fieldError(errFor('start_date'))}
	</div>
	<div class="two">
		<div class="field">
			<label class="label" for="{uid}-st">{t('requests.form.start')}</label>
			<TimeInput id="{uid}-st" bind:value={draft.start_time} invalid={!!errFor('start_time')} />
		</div>
		<div class="field">
			<label class="label" for="{uid}-et">{t('requests.form.end')}</label>
			<TimeInput id="{uid}-et" bind:value={draft.end_time} invalid={!!errFor('end_time')} />
		</div>
	</div>
	{@render fieldError(errFor('start_time', 'end_time'))}
	{#if otMinutes}
		<div class="summary" aria-live="polite">
			<span class="medium">{t('requests.form.overtime_hours', { d: formatDuration(otMinutes.mins) })}</span>
			{#if otMinutes.overnight}<span class="muted small-13">{t('requests.form.overnight')}</span>{/if}
		</div>
	{/if}
{:else}
	<div class="field">
		<label class="label" for="{uid}-cat">{t('requests.form.category')}</label>
		<select id="{uid}-cat" class="select" bind:value={draft.category_id} aria-invalid={!!errFor('category_id')}>
			{#each activeCategories as c (c.id)}
				<option value={c.id}>{categoryLabel(c.code, c.name)}</option>
			{/each}
		</select>
		{@render fieldError(errFor('category_id'))}
	</div>
	<div class="two">
		<div class="field">
			<label class="label" for="{uid}-date">{t('requests.form.date')}</label>
			<DateInput display={SHORT} id="{uid}-date" bind:value={draft.start_date} invalid={!!errFor('start_date')} />
			{@render fieldError(errFor('start_date'))}
		</div>
		<div class="field">
			<label class="label" for="{uid}-amount">{t('requests.form.amount')}</label>
			<MoneyInput id="{uid}-amount" bind:value={draft.amount} invalid={!!errFor('amount')} />
			{@render fieldError(errFor('amount'))}
		</div>
	</div>
{/if}

<!-- Figma 05.5: leave and permit ask the reason before the attachment. -->
{#snippet reasonField()}
	<div class="field">
		<label class="label" for="{uid}-reason">{draft.kind === 'overtime' || draft.kind === 'reimbursement' ? t('requests.form.description') : t('common.reason')}</label>
		<textarea id="{uid}-reason" class="textarea" maxlength="1000" bind:value={draft.reason} aria-invalid={!!errFor('reason')}></textarea>
		{@render fieldError(errFor('reason'))}
	</div>
{/snippet}
{#if reasonFirst}{@render reasonField()}{/if}

{#if draft.kind !== 'overtime'}
	<div class="field">
		<span class="label">
			{fileLabel}
			{#if fileOptional}<span class="muted opt">{t('common.optional')}</span>{/if}
		</span>
		<input bind:this={fileInput} class="visually-hidden" type="file" accept="image/*,application/pdf" onchange={pick} aria-label={fileLabel} tabindex="-1" />
		{#if draft.kind === 'reimbursement'}
			<div class="tiles-row">
				{#if draft.file}
					<div class="photo">
						{#if fileUrl}<img src={fileUrl} alt={draft.file.name} />{:else}<Icon name="receipt" size={24} />{/if}
						<span class="fname">{draft.file.name}</span>
					</div>
				{/if}
				<button type="button" class="add" onclick={() => fileInput?.click()}>
					<Icon name="camera" size={20} />
					<span>{draft.file ? t('requests.form.retake') : t('requests.form.add_receipt')}</span>
				</button>
			</div>
		{:else if draft.file}
			<div class="file">
				<span class="thumb">
					{#if fileUrl}<img src={fileUrl} alt="" />{:else}<Icon name="file" size={18} />{/if}
				</span>
				<span class="file-main">
					<span class="ellipsis">{draft.file.name}</span>
					<span class="muted small">{fileSize(draft.file.size)}</span>
				</span>
				<button type="button" class="remove" onclick={() => (draft.file = null)} aria-label={t('requests.form.remove_file')}>
					<Icon name="x" size={16} />
				</button>
			</div>
		{:else}
			<button type="button" class="add wide" onclick={() => fileInput?.click()}>
				<Icon name="paperclip" size={16} />
				<span>{t('requests.form.add_file')}</span>
			</button>
		{/if}
		{@render fieldError(errFor('file'))}
	</div>
{/if}

{#if !reasonFirst}{@render reasonField()}{/if}

{#if draft.kind === 'overtime'}
	<div class="note"><Icon name="info" size={15} /><span>{t('requests.form.overtime_note')}</span></div>
{/if}

<style>
	.two {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 10px;
	}
	.summary {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		min-height: 40px;
		padding: 10px 12px;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
	}
	.small-13 {
		font-size: var(--text-13);
		line-height: var(--lh-13);
	}
	.opt {
		font-weight: var(--weight-regular);
		font-size: var(--text-13);
	}
	.visually-hidden {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}
	.tiles-row {
		display: flex;
		gap: 10px;
	}
	.photo,
	.add {
		width: 96px;
		height: 120px;
		border-radius: var(--radius-md);
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 6px;
		overflow: hidden;
	}
	.photo {
		position: relative;
		background: var(--bg-muted);
		border: 1px solid var(--border-default);
		color: var(--icon-secondary);
	}
	.photo img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
	}
	.fname {
		max-width: 88px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--text-11);
		color: var(--text-secondary);
	}
	.add {
		border: 1px dashed var(--border-default);
		background: var(--bg-surface);
		color: var(--icon-secondary);
		cursor: pointer;
		font-size: var(--text-12);
	}
	.add span {
		color: var(--text-secondary);
	}
	.add.wide {
		width: 100%;
		height: 44px;
		flex-direction: row;
	}
	.add:focus-visible,
	.remove:focus-visible {
		outline: 2px solid var(--icon-primary);
		outline-offset: 1px;
	}
	.file {
		display: flex;
		align-items: center;
		gap: 10px;
		height: 62px;
		padding: 10px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
	}
	.thumb {
		display: grid;
		place-items: center;
		width: 40px;
		height: 40px;
		flex: none;
		border-radius: var(--radius-sm);
		background: var(--bg-muted);
		color: var(--icon-secondary);
		overflow: hidden;
	}
	.thumb img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}
	.file-main {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.remove {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		border: 0;
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
		border-radius: var(--radius-md);
	}
</style>
