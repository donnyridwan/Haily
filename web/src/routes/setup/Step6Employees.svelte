<!--
  01.7 Setup 6 · first employees. Each filled row becomes an employee with an
  invite link; the links are then shown to copy or send over WhatsApp.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { ApiError, get, post } from '#lib/api/client.js';
	import { Button, Icon, toast } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import { filledRows, waLink, type InviteRow } from '#lib/settings/logic.js';
	import type { InviteLink, Location } from '#lib/settings/types.js';
	import { ensureOwnEmployee } from './own-employee.js';

	let {
		busy = $bindable(false),
		sent = $bindable(0),
		showLinks = $bindable(false),
		ondone,
		onempty,
		onlocation
	}: {
		busy?: boolean;
		/** Invites created in this visit (for the finish screen). */
		sent?: number;
		/** True once the invite links are shown: the main button then just continues. */
		showLinks?: boolean;
		ondone: () => void;
		/** Nothing filled in: same as skipping. */
		onempty: () => void;
		/** Go to the location step (no location yet). */
		onlocation: () => void;
	} = $props();

	const empty = (): InviteRow => ({ name: '', phone: '', position: '' });
	let rows = $state<InviteRow[]>([empty(), empty(), empty()]);
	let locations = $state<Location[] | null>(null);
	let locationId = $state<number | null>(null);
	let created = $state<{ name: string; phone: string; link: string }[]>([]);
	let rowErrors = $state<Record<number, string>>({});
	let error = $state<string | null>(null);
	let loadError = $state<string | null>(null);

	async function load() {
		loadError = null;
		try {
			locations = await get<Location[]>('/locations');
			locationId = locations[0]?.id ?? null;
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	onMount(load);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (showLinks) return ondone();
		error = null;
		rowErrors = {};
		const { partial } = filledRows(rows);
		if (partial.length) {
			rowErrors = Object.fromEntries(partial.map((i) => [i, t('setup.row_incomplete')]));
			return;
		}
		if (filledRows(rows).rows.length === 0) return onempty();
		busy = true;
		try {
			await ensureOwnEmployee(locationId);
			for (let i = 0; i < rows.length; i++) {
				const r = rows[i];
				if (!r.name.trim()) continue;
				try {
					const res = await post<{ invite: InviteLink | null }>('/employees', {
						name: r.name.trim(),
						phone: r.phone.trim(),
						position: r.position.trim(),
						location_id: locationId
					});
					if (res.invite) created.push({ name: r.name.trim(), phone: r.phone.trim(), link: location.origin + res.invite.path });
					rows[i] = empty();
				} catch (err) {
					rowErrors = { [i]: tError(err instanceof ApiError ? err.code : 'unknown') };
					return;
				}
			}
			sent = created.length;
			showLinks = true;
			await session.refresh();
		} catch (err) {
			error = err instanceof ApiError ? err.code : 'unknown';
		} finally {
			busy = false;
		}
	}

	function message(c: { name: string; link: string }) {
		return t('setup.whatsapp_message', { name: c.name, business: session.info?.business.name ?? '', link: c.link });
	}
	async function copy(text: string) {
		try {
			await navigator.clipboard.writeText(text);
			toast.show(t('common.copied'));
		} catch {
			toast.show(tError('unknown'), 'error');
		}
	}
</script>

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !locations}
	<p class="hint">{t('common.loading')}</p>
{:else if showLinks}
	<form id="step-form" class="fields" onsubmit={submit}>
		<div class="note" data-tone="green"><Icon name="circleCheck" size={15} /><span>{t('setup.invites_ready')}</span></div>
		<ul class="links">
			{#each created as c (c.link)}
				<li>
					<span class="who">
						<span class="medium ellipsis">{c.name}</span>
						<span class="mono ellipsis">{c.link}</span>
					</span>
					<Button variant="secondary" icon="copy" onclick={() => copy(c.link)}>{t('common.copy')}</Button>
					<a class="wa" href={waLink(message(c), c.phone)} target="_blank" rel="noopener noreferrer">
						<Icon name="message" size={14} />{t('setup.send_whatsapp')}
					</a>
				</li>
			{/each}
		</ul>
	</form>
{:else if locations.length === 0}
	<div class="note" data-tone="yellow">
		<Icon name="mapPinOff" size={15} />
		<span class="spacer">{t('setup.need_location')}</span>
		<Button variant="secondary" onclick={onlocation}>{t('setup.go_location')}</Button>
	</div>
	<form id="step-form" onsubmit={(e) => (e.preventDefault(), onempty())}></form>
{:else}
	<form id="step-form" class="fields" onsubmit={submit}>
		{#if locations.length > 1}
			<label class="field">
				<span class="label">{t('common.location')}</span>
				<select class="select s-select" bind:value={locationId}>
					{#each locations as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
				</select>
			</label>
		{/if}
		<div class="invite-table" role="table" aria-label={t('setup.employees_title')}>
			<div class="head" role="row">
				<span role="columnheader">{t('setup.col_name')}</span>
				<span role="columnheader">{t('setup.col_phone')}</span>
				<span role="columnheader">{t('setup.col_position')}</span>
				<span></span>
			</div>
			{#each rows as r, i (i)}
				<div class="r" role="row">
					<input class="cell" placeholder={t('setup.ph_name')} aria-label={t('setup.col_name')} bind:value={r.name} maxlength="100" aria-invalid={!!rowErrors[i]} />
					<input class="cell" placeholder={t('setup.ph_phone')} aria-label={t('setup.col_phone')} bind:value={r.phone} inputmode="tel" autocomplete="off" aria-invalid={!!rowErrors[i]} />
					<input class="cell" placeholder={t('setup.ph_position')} aria-label={t('setup.col_position')} bind:value={r.position} maxlength="80" aria-invalid={!!rowErrors[i]} />
					<button type="button" class="rm" aria-label={t('setup.remove_row')} onclick={() => (rows = rows.filter((_, j) => j !== i))} disabled={rows.length === 1}>
						<Icon name="x" size={14} />
					</button>
					{#if rowErrors[i]}<span class="field-error row-err" role="alert">{rowErrors[i]}</span>{/if}
				</div>
			{/each}
		</div>
		<button type="button" class="add" onclick={() => (rows = [...rows, empty()])}><Icon name="userPlus" size={14} />{t('setup.add_row')}</button>
		<div class="hint-box"><Icon name="link" size={15} /><span>{t('setup.invite_note')}</span></div>
		{#if error}<p class="field-error" role="alert">{tError(error)}</p>{/if}
	</form>
{/if}

<style>
	.invite-table {
		border: 1px solid var(--border-default);
		border-radius: 10px;
		overflow: hidden;
	}
	.head,
	.r {
		display: grid;
		grid-template-columns: 170px 150px 1fr 28px;
		align-items: center;
		gap: 12px;
		padding: 0 8px 0 14px;
	}
	.head {
		height: 34px;
		background: var(--bg-subtle);
		border-bottom: 1px solid var(--border-subtle);
		font-size: var(--text-12);
		font-weight: var(--weight-medium);
		color: var(--text-secondary);
	}
	.r {
		min-height: 44px;
	}
	.r + .r {
		border-top: 1px solid var(--border-subtle);
	}
	.cell {
		width: 100%;
		min-width: 0;
		height: 32px;
		border: 0;
		border-radius: var(--radius-sm);
		background: transparent;
		color: var(--text-primary);
		font: inherit;
		font-size: var(--text-13);
		outline: none;
	}
	.cell:focus {
		background: var(--bg-subtle);
	}
	.cell::placeholder {
		color: var(--text-tertiary);
	}
	.cell[aria-invalid='true'] {
		box-shadow: inset 0 -1px 0 var(--status-red-text);
	}
	.row-err {
		grid-column: 1 / -1;
		padding-bottom: 8px;
	}
	.rm {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border: 0;
		border-radius: var(--radius-sm);
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
	}
	.rm:disabled {
		visibility: hidden;
	}
	.add {
		align-self: flex-start;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-body);
		font: inherit;
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		cursor: pointer;
	}
	.hint-box {
		display: flex;
		align-items: flex-start;
		gap: 10px;
		padding: 10px 12px;
		border-radius: 10px;
		background: var(--bg-subtle);
		color: var(--text-body);
		font-size: var(--text-12);
		line-height: var(--lh-12);
	}
	.hint-box :global(svg) {
		flex: none;
		color: var(--icon-secondary);
	}
	.links {
		list-style: none;
		margin: 0;
		padding: 0;
		border: 1px solid var(--border-default);
		border-radius: 10px;
	}
	.links li {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 14px;
	}
	.links li + li {
		border-top: 1px solid var(--border-subtle);
	}
	.who {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-12);
		color: var(--text-secondary);
	}
	.wa {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 28px;
		padding: 0 10px;
		border-radius: var(--radius-sm);
		background: var(--action-primary-bg);
		color: var(--action-primary-text);
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		text-decoration: none;
		white-space: nowrap;
	}
	@media (max-width: 760px) {
		.head {
			display: none;
		}
		.r {
			grid-template-columns: 1fr 1fr 28px;
			padding: 6px 8px 6px 12px;
			row-gap: 0;
		}
		.r .cell:nth-child(3) {
			grid-column: 1 / 3;
			grid-row: 2;
		}
		.r .rm {
			grid-column: 3;
			grid-row: 1;
		}
		.links li {
			flex-wrap: wrap;
		}
		.who {
			flex-basis: 100%;
		}
	}
</style>
