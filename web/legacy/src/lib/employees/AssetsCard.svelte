<!-- 11.4 Assets an employee holds: records only (no stock or prices). -->
<script lang="ts">
	import { del, get, patch, post } from '#lib/api/client.js';
	import { Badge, Button, DateInput, Dialog, Empty, Icon, toast } from '#lib/components/index.js';
	import { formatDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { errorOf, today } from './labels.js';
	import Menu from './Menu.svelte';
	import ProfileCard from './ProfileCard.svelte';
	import type { Asset } from './types.js';

	let { employeeId }: { employeeId: number } = $props();

	let rows = $state<Asset[]>([]);
	type Edit = { id: number | null; name: string; note: string; handed_on: string; returned_on: string };
	let edit = $state<Edit | null>(null);
	let open = $state(false);
	let error = $state<{ code: string; field?: string } | null>(null);
	let busy = $state(false);

	async function load() {
		rows = await get<Asset[]>(`/employees/${employeeId}/assets`).catch(() => []);
	}
	$effect(() => {
		void employeeId;
		load();
	});

	function openEdit(a: Asset | null) {
		edit = a
			? { id: a.id, name: a.name, note: a.note, handed_on: a.handed_on, returned_on: a.returned_on ?? '' }
			: { id: null, name: '', note: '', handed_on: today(), returned_on: '' };
		error = null;
		open = true;
	}
	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!edit) return;
		busy = true;
		error = null;
		try {
			const body = { name: edit.name, note: edit.note, handed_on: edit.handed_on };
			if (edit.id === null) await post(`/employees/${employeeId}/assets`, body);
			else await patch(`/assets/${edit.id}`, { ...body, returned_on: edit.returned_on || null });
			open = false;
			toast.show(t('common.saved'));
			load();
		} catch (err) {
			error = errorOf(err);
		} finally {
			busy = false;
		}
	}
	async function markReturned(a: Asset, returned: boolean) {
		try {
			await patch(`/assets/${a.id}`, { returned_on: returned ? today() : null });
			load();
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
	}
	async function remove(a: Asset) {
		try {
			await del(`/assets/${a.id}`);
			toast.show(t('employees.assets.deleted'));
			load();
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
	}
	const held = $derived(rows.filter((a) => !a.returned_on).length);
</script>

<ProfileCard icon="layers" title={t('employees.assets.title')} count={held} flush>
	{#snippet right()}
		<Button size="sm" icon="plus" onclick={() => openEdit(null)}>{t('employees.assets.add')}</Button>
	{/snippet}
	{#if rows.length === 0}
		<Empty icon="layers" title={t('employees.assets.empty')} text={t('employees.assets.empty_text')} />
	{:else}
		<table class="table">
			<thead>
				<tr>
					<th>{t('employees.assets.col_name')}</th>
					<th style:width="140px">{t('employees.assets.col_note')}</th>
					<th style:width="130px">{t('employees.assets.col_handed')}</th>
					<th style:width="130px">{t('employees.assets.col_status')}</th>
					<th style:width="44px"><span class="visually-hidden">{t('employees.detail.more')}</span></th>
				</tr>
			</thead>
			<tbody>
				{#each rows as a (a.id)}
					<tr>
						<td><span class="name"><Icon name="layers" size={14} />{a.name}</span></td>
						<td data-label={t('employees.assets.col_note')} class="muted">{a.note || '–'}</td>
						<td data-label={t('employees.assets.col_handed')}>{formatDate(a.handed_on)}</td>
						<td data-label={t('employees.assets.col_status')}>
							{#if a.returned_on}
								<Badge tone="gray" label={t('employees.assets.returned_on', { date: formatDate(a.returned_on) })} />
							{:else}
								<Badge tone="green" label={t('employees.assets.held')} />
							{/if}
						</td>
						<td class="acts">
							<Menu
								label={t('employees.assets.menu', { name: a.name })}
								items={[
									a.returned_on
										? { label: t('employees.assets.mark_held'), icon: 'refresh', onclick: () => markReturned(a, false) }
										: { label: t('employees.assets.mark_returned'), icon: 'check', onclick: () => markReturned(a, true) },
									{ label: t('common.edit'), icon: 'edit', onclick: () => openEdit(a) },
									{ label: t('common.delete'), icon: 'trash', danger: true, onclick: () => remove(a) }
								]}
							/>
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{/if}
</ProfileCard>

<Dialog bind:open title={t(edit?.id ? 'employees.assets.edit_title' : 'employees.assets.add_title')} width={440}>
	{#if edit}
		<form id="asset-form" class="stack" onsubmit={save}>
			<label class="field">
				<span class="label">{t('employees.assets.col_name')}</span>
				<input class="input" bind:value={edit.name} required maxlength="100" placeholder={t('employees.assets.name_ph')} aria-invalid={error?.field === 'name'} />
			</label>
			<label class="field">
				<span class="label">{t('employees.assets.col_note')} <span class="muted">{t('common.optional')}</span></span>
				<input class="input" bind:value={edit.note} maxlength="200" placeholder={t('employees.assets.note_ph')} />
			</label>
			<div class="field">
				<span class="label">{t('employees.assets.col_handed')}</span>
				<DateInput bind:value={edit.handed_on} required label={t('employees.assets.col_handed')} />
			</div>
			{#if edit.id !== null && edit.returned_on}
				<div class="field">
					<span class="label">{t('employees.assets.returned')}</span>
					<DateInput bind:value={edit.returned_on} label={t('employees.assets.returned')} />
				</div>
			{/if}
			{#if error}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
		</form>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="asset-form" size="md" icon="check" disabled={busy}>{t('common.save')}</Button>
	{/snippet}
</Dialog>

<style>
	.name {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}
	.acts {
		text-align: right;
	}
</style>
