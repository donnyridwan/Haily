<!-- 08.7 Admins: list, make an employee Admin, revoke (the owner can't be revoked). -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { ApiError, del, get, post } from '#lib/api/client.js';
	import { Avatar, Badge, Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { formatDate, isoDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import SettingsTitle from '#lib/settings/SettingsTitle.svelte';
	import type { AdminRow } from '#lib/settings/types.js';

	let rows = $state<AdminRow[] | null>(null);
	let loadError = $state<string | null>(null);
	let pickOpen = $state(false);
	let picked = $state<number | null>(null);
	let revoking = $state<AdminRow | null>(null);
	let revokeOpen = $state(false);
	let busy = $state(false);
	let error = $state<string | null>(null);

	const admins = $derived((rows ?? []).filter((r) => r.is_admin));
	const candidates = $derived((rows ?? []).filter((r) => !r.is_admin));

	async function load() {
		loadError = null;
		try {
			rows = await get<AdminRow[]>('/settings/admins');
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	$effect(() => {
		load();
	});

	function sub(r: AdminRow): string {
		if (r.is_owner) return r.employee_id ? t('settings.admins.owner_employee') : t('settings.admins.owner');
		return r.position ?? r.phone ?? r.email ?? '';
	}

	async function grant(e: SubmitEvent) {
		e.preventDefault();
		const user = candidates.find((c) => c.id === picked);
		if (!user) return;
		busy = true;
		error = null;
		try {
			await post(`/settings/admins/${user.id}`);
			pickOpen = false;
			picked = null;
			toast.show(t('settings.admins.granted', { name: user.name }));
			await load();
		} catch (err) {
			error = err instanceof ApiError ? err.code : 'unknown';
		} finally {
			busy = false;
		}
	}

	async function revoke() {
		const r = revoking;
		if (!r) return;
		busy = true;
		error = null;
		try {
			await del(`/settings/admins/${r.id}`);
			revokeOpen = false;
			toast.show(t('settings.admins.revoked', { name: r.name }));
			if (r.id === session.user?.id) {
				await session.refresh();
				goto('/me');
				return;
			}
			await load();
		} catch (err) {
			error = err instanceof ApiError ? err.code : 'unknown';
		} finally {
			busy = false;
		}
	}
</script>

<SettingsTitle title={t('settings.nav.admins')} subtitle={t('settings.admins.subtitle')}>
	<Button size="md" icon="shield" onclick={() => ((error = null), (pickOpen = true))}>{t('settings.admins.make')}</Button>
</SettingsTitle>

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !rows}
	<p class="hint">{t('common.loading')}</p>
{:else}
	<div class="s-card table-card">
		<table class="table cols">
			<colgroup><col /><col class="w-role" /><col class="w-since" /><col class="w-act" /></colgroup>
			<thead>
				<tr><th>{t('settings.admins.col_name')}</th><th>{t('settings.admins.col_role')}</th><th>{t('settings.admins.col_since')}</th><th class="right"><span class="sr-only">{t('settings.admins.col_actions')}</span></th></tr>
			</thead>
			<tbody>
				{#each admins as r (r.id)}
					<tr>
						<td>
							<span class="who">
								<Avatar name={r.name} size={24} />
								<span class="who-text">
									<span class="ellipsis">{r.name}</span>
									{#if sub(r)}<span class="small muted ellipsis">{sub(r)}</span>{/if}
								</span>
							</span>
						</td>
						<td data-label={t('settings.admins.col_role')}>
							<Badge tone="gray" label={r.is_owner ? t('settings.admins.role_owner') : t('settings.admins.role_admin')} />
						</td>
						<td data-label={t('settings.admins.col_since')}>{r.admin_since ? formatDate(isoDate(new Date(r.admin_since), session.tz)) : '–'}</td>
						<td class="right" class:hide-phone={r.is_owner}>
							{#if r.is_owner}
								<span class="tertiary" aria-label={t('settings.admins.owner_locked')}>–</span>
							{:else}
								<Button variant="danger" icon="userX" onclick={() => ((revoking = r), (error = null), (revokeOpen = true))}>{t('settings.admins.revoke')}</Button>
							{/if}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	<p class="s-note"><Icon name="info" size={15} /><span>{t('settings.admins.note')}</span></p>
{/if}

<Dialog bind:open={pickOpen} title={t('settings.admins.make')} width={440}>
	{#if candidates.length === 0}
		<p class="hint">{t('settings.admins.pick_empty')}</p>
	{:else}
		<form id="grant-form" class="stack" onsubmit={grant}>
			<label class="field">
				<span class="label">{t('settings.admins.pick_label')}</span>
				<select class="select" bind:value={picked} required>
					<option value={null} disabled>{t('settings.admins.pick_placeholder')}</option>
					{#each candidates as c (c.id)}<option value={c.id}>{c.position ? `${c.name} · ${c.position}` : c.name}</option>{/each}
				</select>
				<span class="help">{t('settings.admins.pick_help')}</span>
			</label>
			{#if error}<p class="field-error" role="alert">{tError(error)}</p>{/if}
		</form>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (pickOpen = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="grant-form" size="md" icon="shield" disabled={busy || picked === null}>{t('settings.admins.make')}</Button>
	{/snippet}
</Dialog>

<Dialog bind:open={revokeOpen} title={t('settings.admins.revoke_title', { name: revoking?.name ?? '' })} width={440}>
	<p class="text">{t('settings.admins.revoke_text', { name: revoking?.name ?? '' })}</p>
	{#if error}<p class="field-error" role="alert">{tError(error)}</p>{/if}
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (revokeOpen = false)}>{t('common.cancel')}</Button>
		<Button variant="danger" size="md" icon="userX" disabled={busy} onclick={revoke}>{t('settings.admins.revoke')}</Button>
	{/snippet}
</Dialog>

<style>
	.table-card {
		max-width: 720px;
		overflow: hidden;
	}
	.table-card + :global(.s-note) {
		max-width: 720px;
	}
	.w-role {
		width: 166px;
	}
	.w-since {
		width: 130px;
	}
	.w-act {
		width: 136px;
	}
	@media (min-width: 761px) {
		td {
			height: 60px;
		}
	}
	.who {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.who-text {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}
	.right {
		text-align: right;
	}
	.text {
		margin: 0;
		color: var(--text-body);
	}
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
	}
	@media (max-width: 760px) {
		.table-card {
			border: 0;
			background: none;
		}
		.table-card :global(tr) {
			margin: 0 0 10px !important;
		}
		.table-card :global(tbody) {
			padding-top: 0 !important;
		}
	}
</style>
