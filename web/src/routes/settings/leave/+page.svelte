<!-- 08.6 Leave & time-off types and reimbursement categories. Changes apply per row. -->
<script lang="ts">
	import { ApiError, get, patch, post } from '#lib/api/client.js';
	import { Badge, Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import NumberUnit from '#lib/settings/NumberUnit.svelte';
	import SettingsTitle from '#lib/settings/SettingsTitle.svelte';
	import Toggle from '#lib/settings/Toggle.svelte';
	import { categoryName, leaveTypeName } from '#lib/settings/names.js';
	import type { BusinessSettings, Category, LeaveType } from '#lib/settings/types.js';

	let types = $state<LeaveType[] | null>(null);
	let cats = $state<Category[] | null>(null);
	let defaultDays = $state(12);
	let loadError = $state<string | null>(null);

	type Edit =
		| { kind: 'type'; id: number | null; code: string | null; name: string; category: LeaveType['category']; deducts_quota: boolean; needs_attachment: boolean; active: boolean }
		| { kind: 'category'; id: number | null; code: string | null; name: string; active: boolean };
	let edit = $state<Edit | null>(null);
	let open = $state(false);
	let error = $state<{ code: string; field?: string } | null>(null);
	let saving = $state(false);

	async function load() {
		loadError = null;
		try {
			const [lt, rc, biz] = await Promise.all([
				get<LeaveType[]>('/leave-types'),
				get<Category[]>('/reimbursement-categories'),
				get<BusinessSettings>('/settings/business')
			]);
			types = lt;
			cats = rc;
			defaultDays = biz.default_leave_days;
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	$effect(() => {
		load();
	});

	function fail(err: unknown) {
		toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
	}
	async function setDeducts(lt: LeaveType, v: boolean) {
		try {
			await patch(`/settings/leave-types/${lt.id}`, { deducts_quota: v });
		} catch (err) {
			lt.deducts_quota = !v;
			fail(err);
		}
	}
	async function saveDefaultDays(v: number) {
		try {
			const b = await patch<BusinessSettings>('/settings/business', { default_leave_days: Number(v) || 0 });
			defaultDays = b.default_leave_days;
			toast.show(t('common.saved'));
			await session.refresh();
		} catch (err) {
			fail(err);
		}
	}

	function openType(lt: LeaveType | null) {
		edit = lt
			? { kind: 'type', ...lt }
			: { kind: 'type', id: null, code: null, name: '', category: 'leave', deducts_quota: false, needs_attachment: false, active: true };
		error = null;
		open = true;
	}
	function openCategory(c: Category | null) {
		edit = c ? { kind: 'category', ...c } : { kind: 'category', id: null, code: null, name: '', active: true };
		error = null;
		open = true;
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!edit) return;
		saving = true;
		error = null;
		try {
			if (edit.kind === 'type') {
				const body = {
					name: edit.code ? undefined : edit.name,
					deducts_quota: edit.deducts_quota,
					needs_attachment: edit.needs_attachment,
					active: edit.active
				};
				if (edit.id === null) {
					const { id } = await post<{ id: number }>('/settings/leave-types', { ...body, category: edit.category });
					if (!edit.active) await patch(`/settings/leave-types/${id}`, { active: false });
				} else await patch(`/settings/leave-types/${edit.id}`, body);
			} else {
				const body = { name: edit.code ? undefined : edit.name, active: edit.active };
				if (edit.id === null) {
					const { id } = await post<{ id: number }>('/settings/reimbursement-categories', body);
					if (!edit.active) await patch(`/settings/reimbursement-categories/${id}`, { active: false });
				} else await patch(`/settings/reimbursement-categories/${edit.id}`, body);
			}
			open = false;
			toast.show(t('common.saved'));
			await load();
		} catch (err) {
			error = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
		} finally {
			saving = false;
		}
	}

	const dialogTitle = $derived(
		!edit
			? ''
			: edit.kind === 'type'
				? t(edit.id === null ? 'settings.leave.add_type' : 'settings.leave.edit_type')
				: t(edit.id === null ? 'settings.leave.add_category' : 'settings.leave.edit_category')
	);
</script>

<SettingsTitle title={t('settings.nav.leave')} subtitle={t('settings.leave.subtitle')} />

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !types || !cats}
	<p class="hint">{t('common.loading')}</p>
{:else}
	<div class="cols">
		<section class="s-card">
			<div class="s-card-head">
				<Icon name="sun" size={16} />
				<h2>{t('settings.leave.types_title')}</h2>
				<Button variant="secondary" icon="plus" onclick={() => openType(null)}>{t('common.add')}</Button>
			</div>
			{#each types as lt (lt.id)}
				<div class="item">
					<span class="s-row-text">
						<span class="s-row-title">{leaveTypeName(lt)}</span>
						<span class="small muted">{lt.code ? t('settings.leave.builtin') : t('settings.leave.custom')}</span>
					</span>
					{#if !lt.active}<Badge tone="gray" label={t('status.inactive')} />{/if}
					<span class="hint hide-phone">{t('settings.leave.deducts')}</span>
					<Toggle bind:checked={lt.deducts_quota} label={`${t('settings.leave.deducts')} · ${leaveTypeName(lt)}`} onchange={(v) => setDeducts(lt, v)} />
					<button type="button" class="icon-btn" onclick={() => openType(lt)} aria-label={`${t('common.edit')} · ${leaveTypeName(lt)}`}><Icon name="edit" size={15} /></button>
				</div>
			{/each}
			<div class="foot">
				<label class="spacer" for="default-days">{t('settings.leave.default_days')}</label>
				<NumberUnit id="default-days" bind:value={defaultDays} unit={t('settings.leave.days')} min={0} max={365} width={110} onchange={saveDefaultDays} />
			</div>
		</section>

		<section class="s-card">
			<div class="s-card-head">
				<Icon name="receipt" size={16} />
				<h2>{t('settings.leave.categories_title')}</h2>
				<Button variant="secondary" icon="plus" onclick={() => openCategory(null)}>{t('common.add')}</Button>
			</div>
			{#each cats as c (c.id)}
				<div class="item">
					<span class="s-row-text">
						<span class="s-row-title">{categoryName(c)}</span>
						<span class="small muted">{c.code ? t('settings.leave.builtin') : t('settings.leave.custom')}</span>
					</span>
					{#if !c.active}<Badge tone="gray" label={t('status.inactive')} />{/if}
					<button type="button" class="icon-btn" onclick={() => openCategory(c)} aria-label={`${t('common.edit')} · ${categoryName(c)}`}><Icon name="edit" size={15} /></button>
				</div>
			{/each}
		</section>
	</div>
{/if}

<Dialog bind:open title={dialogTitle} width={440}>
	{#if edit}
		<form id="type-form" class="stack" onsubmit={save}>
			<label class="field">
				<span class="label">{t('settings.leave.name')}</span>
				{#if edit.code}
					<input class="input" value={edit.kind === 'type' ? leaveTypeName(edit) : categoryName(edit)} disabled />
					<span class="help">{t('settings.leave.builtin_name')}</span>
				{:else}
					<input class="input" bind:value={edit.name} required maxlength="60" aria-invalid={error?.field === 'name'} />
					{#if error?.field === 'name'}<span class="field-error">{tError(error.code)}</span>{/if}
				{/if}
			</label>
			{#if edit.kind === 'type'}
				{#if edit.id === null}
					<label class="field">
						<span class="label">{t('settings.leave.group')}</span>
						<select class="select s-select" bind:value={edit.category}>
							<option value="leave">{t('settings.leave.group_leave')}</option>
							<option value="permit">{t('settings.leave.group_permit')}</option>
							<option value="sick">{t('settings.leave.group_sick')}</option>
						</select>
					</label>
				{/if}
				<div class="opt">
					<span class="s-row-text"><span class="s-row-title">{t('settings.leave.deducts')}</span><span class="s-row-desc">{t('settings.leave.deducts_text')}</span></span>
					<Toggle bind:checked={edit.deducts_quota} label={t('settings.leave.deducts')} />
				</div>
				<div class="opt">
					<span class="s-row-text"><span class="s-row-title">{t('settings.leave.needs_attachment')}</span><span class="s-row-desc">{t('settings.leave.needs_attachment_text')}</span></span>
					<Toggle bind:checked={edit.needs_attachment} label={t('settings.leave.needs_attachment')} />
				</div>
			{/if}
			<div class="opt">
				<span class="s-row-text"><span class="s-row-title">{t('status.active')}</span><span class="s-row-desc">{t('settings.leave.active_text')}</span></span>
				<Toggle bind:checked={edit.active} label={t('status.active')} />
			</div>
			{#if error && error.field !== 'name'}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
		</form>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="type-form" size="md" icon="check" disabled={saving}>{t('common.save')}</Button>
	{/snippet}
</Dialog>

<style>
	.cols {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
		align-items: start;
		gap: 16px;
		max-width: 820px;
	}
	.item {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 52px;
		padding: 6px 16px;
		border-bottom: 1px solid var(--border-subtle);
	}
	.item:last-child {
		border-bottom: 0;
	}
	.foot {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 12px 16px;
		background: var(--bg-subtle);
		border-radius: 0 0 var(--radius-lg) var(--radius-lg);
	}
	.icon-btn {
		display: grid;
		place-items: center;
		width: 29px;
		height: 28px;
		border: 0;
		border-radius: var(--radius-sm);
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
	}
	.icon-btn:hover {
		background: var(--bg-muted);
	}
	.opt {
		display: flex;
		align-items: center;
		gap: 12px;
	}
	@media (max-width: 760px) {
		.cols {
			grid-template-columns: 1fr;
		}
	}
</style>
