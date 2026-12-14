<!-- 08.8 Activity log: read-only, newest first, filter by action type, actor and day, paged by id. -->
<script lang="ts">
	import { ApiError, get, qs } from '#lib/api/client.js';
	import { Avatar, Button, Empty, Icon, type IconName } from '#lib/components/index.js';
	import { formatClock, formatDate, isoDate } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import SettingsTitle from '#lib/settings/SettingsTitle.svelte';
	import { capitalize } from '#lib/settings/logic.js';
	import type { AdminRow, LogRow } from '#lib/settings/types.js';

	const PAGE = 50;
	const GROUPS: Record<string, IconName> = {
		attendance: 'edit',
		request: 'inbox',
		payroll: 'send',
		employee: 'userPlus',
		document: 'file',
		warning: 'flag',
		schedule: 'calendar',
		shift: 'clock',
		announcement: 'megaphone',
		location: 'mapPin',
		settings: 'settings',
		admin: 'shield',
		account: 'key',
		backup: 'database',
		photos: 'trash',
		setup: 'building'
	};

	let rows = $state<LogRow[] | null>(null);
	let more = $state(false);
	let loading = $state(false);
	let loadError = $state<string | null>(null);
	let action = $state('');
	let actor = $state<number | ''>('');
	let date = $state('');
	let people = $state<AdminRow[]>([]);

	async function fetchPage(before?: number) {
		loading = true;
		loadError = null;
		try {
			const page = await get<LogRow[]>(`/activity${qs({ limit: PAGE, before_id: before, action, actor_id: actor, date })}`);
			rows = before ? [...(rows ?? []), ...page] : page;
			more = page.length === PAGE;
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		} finally {
			loading = false;
		}
	}
	$effect(() => {
		void [action, actor, date];
		fetchPage();
	});
	$effect(() => {
		get<AdminRow[]>('/settings/admins')
			.then((r) => (people = r))
			.catch(() => {});
	});

	function when(at: string): string {
		return `${formatDate(isoDate(new Date(at), session.tz), { year: false })} ${formatClock(at, session.tz)}`;
	}
	function label(a: string): string {
		const key = `activity_action.${a}`;
		const text = t(key);
		return text === key ? a : capitalize(text);
	}
	function icon(a: string): IconName {
		return GROUPS[a.split('.')[0]] ?? 'history';
	}
	function detail(r: LogRow): string {
		const d = r.details ?? {};
		if (r.action === 'settings.updated') {
			return Object.keys(d)
				.map((k) => {
					const key = `settings.setting_key.${k}`;
					const name = t(key);
					return name === key ? k : name;
				})
				.join(', ');
		}
		for (const k of ['name', 'business', 'position', 'title']) {
			if (typeof d[k] === 'string' && d[k] !== r.target_name) return d[k] as string;
		}
		if (typeof d.files === 'number') return t('settings.activity.files', { n: d.files });
		return '';
	}
</script>

<SettingsTitle title={t('settings.nav.activity')} subtitle={t('settings.activity.subtitle')} />

<div class="filters">
	<label class="chip">
		<Icon name="layers" size={14} />
		<span class="sr-only">{t('settings.activity.filter_action')}</span>
		<select class:ph={!action} bind:value={action}>
			<option value="">{t('settings.activity.filter_action')}</option>
			{#each Object.keys(GROUPS) as g (g)}<option value={g}>{t(`settings.activity.group.${g}`)}</option>{/each}
		</select>
	</label>
	<label class="chip">
		<Icon name="user" size={14} />
		<span class="sr-only">{t('settings.activity.filter_actor')}</span>
		<select class:ph={!actor} bind:value={actor}>
			<option value="">{t('settings.activity.filter_actor')}</option>
			{#each people as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
		</select>
	</label>
	<!-- Figma 08.8: "Tanggal: 1–10 Des"; a transparent native date input covers the chip. -->
	<label class="chip date-chip">
		<Icon name="calendar" size={14} />
		<span>{t('settings.activity.filter_date')}{#if date}: <b>{formatDate(date, { year: false })}</b>{/if}</span>
		<input type="date" bind:value={date} aria-label={t('settings.activity.filter_date')} onclick={(e) => e.currentTarget.showPicker?.()} />
	</label>
	<span class="spacer"></span>
	{#if rows && !more}<span class="hint">{t('settings.activity.count', { n: rows.length })}</span>{/if}
</div>

{#if loadError}
	<LoadError code={loadError} onretry={() => fetchPage()} />
{:else if !rows}
	<p class="hint">{t('common.loading')}</p>
{:else if rows.length === 0}
	<div class="card"><Empty icon="history" title={t('settings.activity.empty')} /></div>
{:else}
	<div class="log-card">
		<table class="table cols">
			<colgroup><col class="c-time" /><col class="c-actor" /><col class="c-action" /><col /></colgroup>
			<thead>
				<tr>
					<th>{t('settings.activity.col_time')}</th>
					<th>{t('settings.activity.col_actor')}</th>
					<th>{t('settings.activity.col_action')}</th>
					<th>{t('settings.activity.col_details')}</th>
				</tr>
			</thead>
			<tbody>
				{#each rows as r (r.id)}
					{@const d = detail(r)}
					<tr>
						<td class="mono">{when(r.at)}</td>
						<td data-label={t('settings.activity.col_actor')}>
							<span class="who">
								{#if r.actor_name}<Avatar name={r.actor_name} size={22} />{r.actor_name}{:else}<span class="muted">{t('settings.activity.system')}</span>{/if}
							</span>
						</td>
						<td data-label={t('settings.activity.col_action')}>
							<span class="act"><Icon name={icon(r.action)} size={16} />{label(r.action)}</span>
						</td>
						<td data-label={t('settings.activity.col_details')}>
							{#if r.target_name || d}
								<span class="det">
									{#if r.target_name}<span>{r.target_name}</span>{/if}
									{#if d}<span class="small muted">{d}</span>{/if}
								</span>
							{:else}
								<span class="tertiary">–</span>
							{/if}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	{#if more}
		<div class="more"><Button variant="secondary" size="md" disabled={loading} onclick={() => fetchPage(rows?.at(-1)?.id)}>{t('common.load_more')}</Button></div>
	{/if}
{/if}

<style>
	.filters {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 6px;
	}
	.chip {
		border-radius: 7px;
	}
	.date-chip {
		position: relative;
	}
	.date-chip b {
		font-weight: var(--weight-medium);
		color: var(--text-primary);
	}
	.date-chip input {
		position: absolute;
		inset: 0;
		width: 100%;
		opacity: 0;
		border: 0;
		cursor: pointer;
	}
	.date-chip input::-webkit-calendar-picker-indicator {
		position: absolute;
		inset: 0;
		width: auto;
		height: auto;
		cursor: pointer;
	}
	.chip select {
		font: inherit;
		font-weight: var(--weight-regular);
		color: var(--text-body);
		cursor: pointer;
	}
	.log-card {
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
		overflow: hidden;
	}
	/* Figma 08.8 column widths. */
	.c-time {
		width: 142px;
	}
	.c-actor {
		width: 176px;
	}
	.c-action {
		width: 186px;
	}
	@media (min-width: 761px) {
		td {
			height: 56px;
		}
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-13);
		color: var(--text-secondary);
		white-space: nowrap;
	}
	.who,
	.act {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.act {
		color: var(--text-body);
	}
	.act :global(svg) {
		flex: none;
		color: var(--icon-secondary);
	}
	.det {
		display: flex;
		flex-direction: column;
	}
	.more {
		display: flex;
		justify-content: center;
	}
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
	}
	@media (max-width: 760px) {
		.log-card {
			border: 0;
			overflow: visible;
		}
		.log-card :global(tr) {
			margin: 0 0 10px !important;
		}
		.log-card :global(tbody) {
			padding-top: 0 !important;
		}
	}
</style>
