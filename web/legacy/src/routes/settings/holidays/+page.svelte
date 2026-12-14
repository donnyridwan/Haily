<!-- 11.6 Public holidays: built-in national list plus the business's own days off. -->
<script lang="ts">
	import { ApiError, del, get, patch, post } from '#lib/api/client.js';
	import { Button, DateInput, Dialog, Icon, toast } from '#lib/components/index.js';
	import { formatDate, isoDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import SettingsTitle from '#lib/settings/SettingsTitle.svelte';
	import Toggle from '#lib/settings/Toggle.svelte';
	import type { Holiday, Location } from '#lib/settings/types.js';

	let year = $state(Number(isoDate(new Date(), session.tz).slice(0, 4)));
	let rows = $state<Holiday[] | null>(null);
	let locations = $state<Location[]>([]);
	let loadError = $state<string | null>(null);
	let filling = $state(false);

	type Edit = { id: number | null; date: string; name: string; location_id: number | null };
	let edit = $state<Edit | null>(null);
	let open = $state(false);
	let error = $state<{ code: string; field?: string } | null>(null);
	let saving = $state(false);

	async function load() {
		loadError = null;
		try {
			const [h, l] = await Promise.all([get<Holiday[]>(`/holidays?year=${year}`), get<Location[]>('/locations')]);
			rows = h;
			locations = l;
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	$effect(() => {
		void year;
		load();
	});

	function fail(err: unknown) {
		toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
	}
	async function setObserved(h: Holiday, v: boolean) {
		try {
			await patch(`/settings/holidays/${h.id}`, { observed: v });
		} catch (err) {
			h.observed = !v;
			fail(err);
		}
	}
	async function fill() {
		filling = true;
		try {
			const { added } = await post<{ added: number }>('/settings/holidays/fill', { year });
			toast.show(t('settings.holidays.filled', { n: added }));
			await load();
		} catch (err) {
			fail(err);
		} finally {
			filling = false;
		}
	}

	function openEdit(h: Holiday | null) {
		edit = h ? { id: h.id, date: h.date, name: h.name, location_id: h.location_id } : { id: null, date: `${year}-01-01`, name: '', location_id: null };
		error = null;
		open = true;
	}
	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!edit) return;
		saving = true;
		error = null;
		try {
			const body = { date: edit.date, name: edit.name, location_id: edit.location_id };
			if (edit.id === null) await post('/settings/holidays', body);
			else await patch(`/settings/holidays/${edit.id}`, body);
			open = false;
			toast.show(t('common.saved'));
			if (edit.date.slice(0, 4) !== String(year)) year = Number(edit.date.slice(0, 4));
			else await load();
		} catch (err) {
			error = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
		} finally {
			saving = false;
		}
	}
	async function remove() {
		if (!edit?.id) return;
		saving = true;
		try {
			await del(`/settings/holidays/${edit.id}`);
			open = false;
			toast.show(t('settings.holidays.deleted'));
			await load();
		} catch (err) {
			fail(err);
		} finally {
			saving = false;
		}
	}
</script>

<SettingsTitle title={t('settings.nav.holidays')} subtitle={t('settings.holidays.subtitle')} />

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !rows}
	<p class="hint">{t('common.loading')}</p>
{:else}
	<section class="s-card holidays">
		<div class="s-card-head">
			<Icon name="calendar" size={16} />
			<button type="button" class="year-btn" onclick={() => (year -= 1)} aria-label={t('settings.holidays.prev_year')}><Icon name="chevronLeft" size={14} /></button>
			<h2>{t('settings.holidays.card_title', { year })}</h2>
			<button type="button" class="year-btn" onclick={() => (year += 1)} aria-label={t('settings.holidays.next_year')}><Icon name="chevronRight" size={14} /></button>
			<span class="spacer"></span>
			<Button variant="secondary" icon="refresh" onclick={fill} disabled={filling}>{t('settings.holidays.fill', { year })}</Button>
			<Button variant="secondary" icon="plus" onclick={() => openEdit(null)}>{t('common.add')}</Button>
		</div>
		{#if rows.length === 0}
			<p class="empty hint">{t('settings.holidays.empty', { year })}</p>
		{:else}
			<div class="item head hide-phone">
				<span class="spacer small muted">{t('settings.holidays.col_name')}</span>
				<span class="small muted">{t('settings.holidays.col_kind')}</span>
				<span class="small muted obs">{t('settings.holidays.col_observed')}</span>
				<span class="icon-gap"></span>
			</div>
			{#each rows as h (h.id)}
				<div class="item">
					<span class="s-row-text spacer">
						<span class="s-row-title">{h.name}</span>
						<span class="small muted">{formatDate(h.date, { weekday: true })}{h.location_name ? ` · ${h.location_name}` : ''}</span>
					</span>
					<span class="hint kind">{t(`settings.holidays.kind_${h.kind}`)}</span>
					<Toggle bind:checked={h.observed} label={`${t('settings.holidays.col_observed')} · ${h.name}`} onchange={(v) => setObserved(h, v)} />
					<button type="button" class="icon-btn" onclick={() => openEdit(h)} aria-label={`${t('common.edit')} · ${h.name}`}><Icon name="edit" size={15} /></button>
				</div>
			{/each}
		{/if}
		<p class="foot small muted">{t('settings.holidays.note')}</p>
	</section>
{/if}

<Dialog bind:open title={t(edit?.id ? 'settings.holidays.edit_title' : 'settings.holidays.add_title')} width={440}>
	{#if edit}
		<form id="holiday-form" class="stack" onsubmit={save}>
			<div class="field">
				<span class="label">{t('settings.holidays.date')}</span>
				<DateInput bind:value={edit.date} required display={{ weekday: true }} label={t('settings.holidays.date')} invalid={error?.field === 'date'} />
			</div>
			<label class="field">
				<span class="label">{t('settings.holidays.name')}</span>
				<input class="input" bind:value={edit.name} required maxlength="100" aria-invalid={error?.field === 'name'} />
			</label>
			<label class="field">
				<span class="label">{t('settings.holidays.applies')}</span>
				<select class="select" bind:value={edit.location_id}>
					<option value={null}>{t('settings.holidays.everyone')}</option>
					{#each locations as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
				</select>
			</label>
			{#if error}<p class="field-error" role="alert">{tError(error.code)}</p>{/if}
		</form>
	{/if}
	{#snippet footer()}
		{#if edit?.id}<Button variant="danger" size="md" icon="trash" onclick={remove} disabled={saving}>{t('settings.holidays.delete')}</Button><span class="spacer"></span>{/if}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button type="submit" form="holiday-form" size="md" icon="check" disabled={saving}>{t('common.save')}</Button>
	{/snippet}
</Dialog>

<style>
	.holidays {
		max-width: 820px;
	}
	.year-btn {
		display: grid;
		place-items: center;
		width: 24px;
		height: 24px;
		border: 0;
		border-radius: var(--radius-sm);
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
	}
	.year-btn:hover {
		background: var(--bg-muted);
	}
	.item {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 52px;
		padding: 6px 16px;
		border-bottom: 1px solid var(--border-subtle);
	}
	.item.head {
		min-height: 36px;
	}
	.obs {
		width: 70px;
		text-align: right;
	}
	.icon-gap {
		width: 29px;
	}
	.kind {
		white-space: nowrap;
	}
	.empty {
		margin: 0;
		padding: 24px 16px;
	}
	.foot {
		margin: 0;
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
	@media (max-width: 760px) {
		.s-card-head {
			flex-wrap: wrap;
		}
	}
</style>
