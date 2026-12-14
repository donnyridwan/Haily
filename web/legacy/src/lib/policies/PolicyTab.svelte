<!-- 11.7 Announcements · Policies tab: list, write/edit panel, who confirmed. -->
<script lang="ts">
	import { ApiError, del, get, upload } from '#lib/api/client.js';
	import { Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { formatDate, isoDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import AttachmentField from '#lib/requests/AttachmentField.svelte';
	import { session } from '#lib/session.svelte.js';
	import type { Acks, AdminPolicy } from './types.js';

	let { locations, writeOpen = $bindable(false) }: { locations: { id: number; name: string }[]; writeOpen?: boolean } = $props();

	let rows = $state<AdminPolicy[] | null>(null);
	let error = $state<string | null>(null);
	type Edit = { id: number | null; title: string; body: string; location_id: string; attachment_name: string | null; file: File | null; remove: boolean };
	let edit = $state<Edit | null>(null);
	let formError = $state<ApiError | null>(null);
	let busy = $state(false);
	let detail = $state<AdminPolicy | null>(null);
	let acks = $state<Acks | null>(null);
	let detailOpen = $state(false);

	async function load() {
		try {
			rows = await get<AdminPolicy[]>('/policies');
			error = null;
		} catch (e) {
			error = tError(e instanceof ApiError ? e.code : null);
		}
	}
	load();

	$effect(() => {
		if (writeOpen && !edit) edit = { id: null, title: '', body: '', location_id: '', attachment_name: null, file: null, remove: false };
		if (!writeOpen) edit = null;
	});
	function openEdit(p: AdminPolicy) {
		detailOpen = false;
		edit = { id: p.id, title: p.title, body: p.body, location_id: p.location_id ? String(p.location_id) : '', attachment_name: p.attachment_name, file: null, remove: false };
		writeOpen = true;
	}
	async function openDetail(p: AdminPolicy) {
		detail = p;
		acks = null;
		detailOpen = true;
		acks = await get<Acks>(`/policies/${p.id}/acks`).catch(() => null);
	}
	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!edit) return;
		busy = true;
		formError = null;
		try {
			await upload(edit.id ? `/policies/${edit.id}` : '/policies', {
				title: edit.title,
				body: edit.body,
				location_id: edit.location_id || null,
				file: edit.file,
				remove_attachment: edit.remove ? '1' : null
			});
			toast.show(t(edit.id ? 'policies.saved' : 'policies.published'));
			writeOpen = false;
			load();
		} catch (err) {
			formError = err instanceof ApiError ? err : new ApiError(0, 'unknown');
		} finally {
			busy = false;
		}
	}
	async function remove(p: AdminPolicy) {
		try {
			await del(`/policies/${p.id}`);
			detailOpen = false;
			toast.show(t('policies.deleted'));
			load();
		} catch (err) {
			toast.show(tError(err instanceof ApiError ? err.code : null), 'error');
		}
	}
	const when = (ts: string) => formatDate(isoDate(new Date(ts), session.tz));
</script>

{#if error}
	<div class="content"><p class="note" data-tone="red">{error}</p></div>
{:else if !rows}
	<div class="content"><p class="hint">{t('common.loading')}</p></div>
{:else if rows.length === 0}
	<div class="content empty-p">
		<Icon name="file" size={24} />
		<p class="medium">{t('policies.empty_title')}</p>
		<p class="hint">{t('policies.empty_text')}</p>
		<Button size="md" icon="edit" onclick={() => (writeOpen = true)}>{t('policies.write')}</Button>
	</div>
{:else}
	<table class="table">
		<thead>
			<tr>
				<th>{t('policies.col_title')}</th>
				<th style:width="170px">{t('policies.col_audience')}</th>
				<th style:width="160px">{t('policies.col_acked')}</th>
				<th style:width="180px">{t('policies.col_updated')}</th>
			</tr>
		</thead>
		<tbody>
			{#each rows as p (p.id)}
				<tr class="clickable" onclick={() => openDetail(p)}>
					<td>
						<span class="medium ellipsis block">{p.title}</span>
						<span class="small muted ellipsis block">{p.body}</span>
					</td>
					<td data-label={t('policies.col_audience')}>
						<span class="aud"><Icon name={p.location_id ? 'building' : 'users'} size={14} />{p.location_name ?? t('policies.everyone')}</span>
					</td>
					<td data-label={t('policies.col_acked')}>{t('policies.acked_of', { n: p.acked, total: p.audience })}</td>
					<td data-label={t('policies.col_updated')} class="muted">{t('policies.updated', { date: when(p.updated_at), v: p.version })}</td>
				</tr>
			{/each}
		</tbody>
	</table>
{/if}

<Dialog bind:open={writeOpen} panel width={520} title={t(edit?.id ? 'policies.edit_title' : 'policies.write')}>
	{#if edit}
		<form id="policy-form" class="stack" onsubmit={save}>
			<label class="field">
				<span class="label">{t('policies.f_title')}</span>
				<input class="input" bind:value={edit.title} required maxlength="120" aria-invalid={formError?.field === 'title'} />
			</label>
			<label class="field">
				<span class="label">{t('policies.f_body')}</span>
				<textarea class="textarea tall" bind:value={edit.body} required maxlength="20000" aria-invalid={formError?.field === 'body'}></textarea>
			</label>
			<label class="field">
				<span class="label">{t('policies.col_audience')}</span>
				<select class="select" bind:value={edit.location_id}>
					<option value="">{t('policies.everyone')}</option>
					{#each locations as l (l.id)}<option value={String(l.id)}>{l.name}</option>{/each}
				</select>
			</label>
			{#if edit.attachment_name && !edit.remove && !edit.file}
				<div class="field">
					<span class="label">{t('common.attachment')}</span>
					<span class="current"><Icon name="paperclip" size={14} />{edit.attachment_name}<button type="button" class="link" onclick={() => edit && (edit.remove = true)}>{t('common.delete')}</button></span>
				</div>
			{:else}
				<AttachmentField bind:file={edit.file} label={t('common.attachment')} />
			{/if}
			{#if edit.id}<p class="hint">{t('policies.version_note')}</p>{/if}
			{#if formError}<p class="field-error" role="alert">{tError(formError.code)}</p>{/if}
		</form>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (writeOpen = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="policy-form" size="md" icon="send" disabled={busy}>{t(edit?.id ? 'common.save' : 'policies.publish')}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={detailOpen} width={560} title={detail?.title ?? ''} description={detail ? t('policies.updated', { date: when(detail.updated_at), v: detail.version }) : ''}>
	{#if detail}
		<p class="pre body-text">{detail.body}</p>
		{#if detail.attachment_name}
			<a class="file-link" href="/api/v1/policies/{detail.id}/attachment" target="_blank" rel="noopener"><Icon name="paperclip" size={14} />{detail.attachment_name}</a>
		{/if}
		{#if acks}
			<h3 class="label sec">{t('policies.acked_title', { n: acks.acked.length, total: acks.acked.length + acks.pending.length })}</h3>
			{#if acks.pending.length}<p class="small muted">{t('policies.pending_list', { names: acks.pending.map((p) => p.name).join(', ') })}</p>{/if}
		{/if}
	{/if}
	{#snippet footer()}
		{#if detail}
			{@const d = detail}
			<Button variant="destructive" size="md" icon="trash" onclick={() => remove(d)}>{t('common.delete')}</Button>
			<span class="spacer"></span>
			<Button variant="secondary" size="md" icon="edit" onclick={() => openEdit(d)}>{t('common.edit')}</Button>
		{/if}
	{/snippet}
</Dialog>

<style>
	.block {
		display: block;
		max-width: 520px;
	}
	.aud,
	.current {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}
	.link {
		border: 0;
		background: none;
		color: var(--status-red-text);
		cursor: pointer;
		font: inherit;
	}
	.tall {
		min-height: 220px;
	}
	.pre {
		white-space: pre-wrap;
	}
	.body-text {
		margin: 0 0 12px;
		color: var(--text-body);
	}
	.file-link {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--text-primary);
	}
	.sec {
		margin: 16px 0 4px;
	}
	.empty-p {
		align-items: center;
		text-align: center;
		padding: 64px 20px;
		color: var(--icon-secondary);
	}
	.empty-p p {
		margin: 0;
	}
</style>
