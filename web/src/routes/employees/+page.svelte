<!-- Employees list (03.1, 03.2; phone 10.2) with the add-employee panel (03.3) and invite link (03.4). -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { get, post } from '#lib/api/client.js';
	import { Avatar, Badge, Button, Empty, Icon, toast } from '#lib/components/index.js';
	import AddEmployeePanel from '#lib/employees/AddEmployeePanel.svelte';
	import DeactivateDialog from '#lib/employees/DeactivateDialog.svelte';
	import { accountBadge, createLink, errorOf, today, typeLabel, typeTone } from '#lib/employees/labels.js';
	import LinkDialog from '#lib/employees/LinkDialog.svelte';
	import { contractState, filterEmployees, groupByLocation, type ListFilter } from '#lib/employees/logic.js';
	import Menu, { type MenuItem } from '#lib/employees/Menu.svelte';
	import { EMPLOYMENT_TYPES, type EmployeeRow, type LinkCreated, type Location } from '#lib/employees/types.js';
	import { formatDate } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	let rows = $state<EmployeeRow[]>([]);
	let locations = $state<Location[]>([]);
	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let filter = $state<ListFilter>({ q: '', status: 'active', location: null, type: '', sort: 'name' });
	let collapsed = $state<Record<number, boolean>>({});
	let showFilters = $state(false);

	let addOpen = $state(false);
	let linkOpen = $state(false);
	let link = $state<LinkCreated | null>(null);
	let linkName = $state('');
	let deactivateOpen = $state(false);
	let target = $state<EmployeeRow | null>(null);

	async function load() {
		try {
			[rows, locations] = await Promise.all([get<EmployeeRow[]>('/employees?status=all'), get<Location[]>('/locations')]);
			loadError = null;
		} catch (err) {
			loadError = errorOf(err).code;
		} finally {
			loading = false;
		}
	}
	load();

	const now = today();
	const activeCount = $derived(rows.filter((r) => r.active).length);
	const inactiveCount = $derived(rows.length - activeCount);
	const visible = $derived(filterEmployees(rows, filter));
	const groups = $derived(groupByLocation(visible));
	const filtered = $derived(!!filter.q.trim() || filter.location !== null || !!filter.type);

	const photo = (r: EmployeeRow) => (r.has_photo ? `/api/v1/employees/${r.id}/photo` : null);

	function showLink(name: string, l: LinkCreated) {
		linkName = name;
		link = l;
		linkOpen = true;
	}

	async function makeLink(r: EmployeeRow) {
		try {
			showLink(r.name, await createLink(r.user_id, r.has_password ? 'reset' : 'invite'));
			if (!r.has_password) load();
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
	}

	async function reactivate(r: EmployeeRow) {
		try {
			await post(`/employees/${r.id}/reactivate`);
			toast.show(t('employees.detail.reactivated'));
			load();
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
	}

	function menuFor(r: EmployeeRow): MenuItem[] {
		const items: MenuItem[] = [{ label: t('employees.menu.view'), icon: 'user', onclick: () => goto(`/employees/${r.id}`) }];
		if (r.active) {
			items.push({ label: t(r.has_password ? 'employees.menu.reset' : 'employees.menu.invite'), icon: r.has_password ? 'key' : 'link', onclick: () => makeLink(r) });
			items.push({ label: t('employees.menu.deactivate'), icon: 'userX', danger: true, onclick: () => ((target = r), (deactivateOpen = true)) });
		} else {
			items.push({ label: t('employees.menu.reactivate'), icon: 'refresh', onclick: () => reactivate(r) });
		}
		return items;
	}

	/** Phone badge: contract ending first, then an active SP, then the account state, then the job type. */
	function phoneBadge(r: EmployeeRow): { tone: 'red' | 'yellow' | 'gray' | 'blue' | 'green'; label: string } {
		const c = contractState(r.contract_end, now);
		if (r.active && c?.ended) return { tone: 'red', label: t('employees.contract_over') };
		if (r.active && c?.soon) return { tone: 'red', label: t('employees.contract_short', { n: c.days }) };
		if (r.active && r.active_warning) return { tone: 'yellow', label: t('employees.warnings.active_badge', { n: r.active_warning }) };
		if (!r.active || !r.has_password) return accountBadge(r);
		return { tone: typeTone(r.employment_type), label: typeLabel(r.employment_type) };
	}
</script>

<PageHeader title={t('employees.title')} count={loading ? undefined : activeCount}>
	<button type="button" class="icon-btn hide-laptop" aria-label={t('employees.add')} onclick={() => (addOpen = true)}><Icon name="userPlus" size={16} /></button>
</PageHeader>

<div class="bars">
<div class="toolbar bar-a">
	<div class="segs" role="group" aria-label={t('employees.title')}>
		<button type="button" class="segment" aria-pressed={filter.status === 'active'} onclick={() => (filter.status = 'active')}>
			<Icon name="circleCheck" size={14} />{t('employees.tab_active')}<span class="seg-count">{activeCount}</span>
		</button>
		<button type="button" class="segment" aria-pressed={filter.status === 'inactive'} onclick={() => (filter.status = 'inactive')}>
			<Icon name="userX" size={14} />{t('employees.tab_inactive')}<span class="seg-count">{inactiveCount}</span>
		</button>
	</div>
	<span class="spacer"></span>
	<span class="hide-phone"><Button size="md" icon="userPlus" onclick={() => (addOpen = true)}>{t('employees.add')}</Button></span>
</div>

<div class="toolbar bar-b">
	<label class="search-box">
		<Icon name="search" size={14} />
		<input type="search" placeholder={t('employees.search')} aria-label={t('employees.search')} bind:value={filter.q} />
		<button type="button" class="filter-toggle hide-laptop" aria-label={t('employees.sort')} aria-expanded={showFilters} onclick={() => (showFilters = !showFilters)}><Icon name="filter" size={15} /></button>
	</label>
	<span class="divider hide-phone"></span>
	<div class="chips" class:open={showFilters}>
		<label class="chip">
			<Icon name="mapPin" size={14} /><span class="hide-phone">{t('employees.filter_location')}:</span>
			<select bind:value={filter.location} aria-label={t('employees.filter_location')}>
				<option value={null}>{t('common.all')}</option>
				{#each locations as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
			</select>
		</label>
		<label class="chip">
			<Icon name="layers" size={14} /><span class="hide-phone">{t('employees.filter_type')}:</span>
			<select bind:value={filter.type} aria-label={t('employees.filter_type')}>
				<option value="">{t('common.all')}</option>
				{#each EMPLOYMENT_TYPES as ty (ty)}<option value={ty}>{typeLabel(ty)}</option>{/each}
			</select>
		</label>
		<span class="spacer hide-phone"></span>
		<label class="chip">
			<Icon name="sort" size={14} />
			<select bind:value={filter.sort} aria-label={t('employees.sort')}>
				<option value="name">{t('employees.sort_name')}</option>
				<option value="join_new">{t('employees.sort_join_new')}</option>
				<option value="join_old">{t('employees.sort_join_old')}</option>
			</select>
		</label>
	</div>
</div>
</div>

{#if loading}
	<p class="state hint">{t('common.loading')}</p>
{:else if loadError}
	<div class="state">
		<p class="field-error" role="alert">{tError(loadError)}</p>
		<Button variant="secondary" size="md" onclick={load}>{t('common.retry')}</Button>
	</div>
{:else if rows.length === 0}
	<div class="empty">
		<span class="tile"><Icon name="users" size={24} /></span>
		<p class="e-title">{t('employees.empty_title')}</p>
		<p class="e-text">{t('employees.empty_text')}</p>
		<span class="e-act"><Button size="md" icon="userPlus" onclick={() => (addOpen = true)}>{t('employees.add')}</Button></span>
	</div>
{:else if visible.length === 0}
	{#if filtered}
		<Empty icon="search" title={t('employees.no_match')} text={t('employees.no_match_text')} />
	{:else}
		<Empty icon="userX" title={t('employees.empty_inactive')} text={t('employees.empty_inactive_text')} />
	{/if}
{:else}
	<!-- Laptop: table grouped per location -->
	<div class="hide-phone">
		{#each groups as g (g.id)}
			<button type="button" class="group" aria-expanded={!collapsed[g.id]} aria-label={t('employees.group_toggle', { name: g.name })} onclick={() => (collapsed[g.id] = !collapsed[g.id])}>
				<Icon name={collapsed[g.id] ? 'chevronRight' : 'chevronDown'} size={14} />
				<Icon name="building" size={15} />
				<span>{g.name}</span>
				<span class="muted small13">{g.rows.length}</span>
			</button>
			{#if !collapsed[g.id]}
				<table class="emp-table">
					<thead>
						<tr>
							<th>{t('employees.col.name')}</th>
							<th style:width="136px">{t('employees.col.position')}</th>
							<th style:width="126px">{t('employees.col.type')}</th>
							<th style:width="156px">{t('employees.col.join_date')}</th>
							<th style:width="186px">{t('employees.col.contract')}</th>
							<th style:width="166px">{t('employees.col.account')}</th>
							<th style:width="44px"><span class="sr">{t('employees.detail.more')}</span></th>
						</tr>
					</thead>
					<tbody>
						{#each g.rows as r (r.id)}
							{@const c = contractState(r.contract_end, now)}
							{@const acct = accountBadge(r)}
							<tr onclick={() => goto(`/employees/${r.id}`)}>
								<td>
									<a class="who" href="/employees/{r.id}" onclick={(e) => e.stopPropagation()}>
										<Avatar name={r.name} src={photo(r)} size={24} />
										<span class="ellipsis">{r.name}</span>
									</a>
								</td>
								<td><span class="ellipsis cell">{r.position}</span></td>
								<td><Badge tone={typeTone(r.employment_type)} label={typeLabel(r.employment_type)} /></td>
								<td><span class="date"><Icon name="calendar" size={14} />{formatDate(r.join_date)}</span></td>
								<td>
									{#if c && r.active && (c.soon || c.ended)}
										<span class="warn"><Icon name="triangle" size={14} />{c.ended ? t('employees.contract_ended', { date: formatDate(r.contract_end) }) : t('employees.contract_ends_in', { n: c.days })}</span>
									{:else if c}
										<span class="body">{t('employees.contract_until', { date: formatDate(r.contract_end) })}</span>
									{:else}
										<span class="tertiary">–</span>
									{/if}
								</td>
								<td><Badge tone={acct.tone} label={acct.label} /></td>
								<td class="act"><Menu label={t('employees.row_menu', { name: r.name })} items={menuFor(r)} /></td>
							</tr>
						{/each}
					</tbody>
				</table>
			{/if}
		{/each}
	</div>

	<!-- Phone: one list card -->
	<div class="hide-laptop phone-list">
		<ul class="list card">
			{#each visible as r (r.id)}
				{@const b = phoneBadge(r)}
				<li>
					<a class="list-item" href="/employees/{r.id}">
						<Avatar name={r.name} src={photo(r)} size={24} />
						<span class="list-main">
							<span class="ellipsis medium">{r.name}</span>
							<span class="ellipsis hint">{r.position} · {r.location_name}</span>
						</span>
						<Badge tone={b.tone} label={b.label} />
					</a>
				</li>
			{/each}
		</ul>
	</div>
{/if}

<AddEmployeePanel bind:open={addOpen} {locations} oncreated={(r) => (load(), r.invite && showLink(r.name, r.invite))} />
<LinkDialog bind:open={linkOpen} {link} name={linkName} />
<DeactivateDialog bind:open={deactivateOpen} employee={target} ondone={load} />

<style>
	.bars {
		display: flex;
		flex-direction: column;
	}
	.bar-a {
		min-height: 56px;
	}
	.bar-b {
		min-height: 54px;
	}
	.segs {
		display: flex;
		gap: 8px;
	}
	.segment {
		font-size: var(--text-14);
		font-weight: var(--weight-regular);
	}
	.segment :global(.icon) {
		color: var(--icon-secondary);
	}
	.segment[aria-pressed='true'] :global(.icon) {
		color: var(--icon-primary);
	}
	.seg-count {
		font-size: var(--text-13);
		color: var(--text-secondary);
		font-weight: var(--weight-regular);
	}
	.search-box {
		width: 240px;
		background: var(--bg-surface);
	}
	.filter-toggle {
		display: grid;
		place-items: center;
		border: 0;
		background: none;
		color: var(--icon-secondary);
		padding: 0;
		cursor: pointer;
	}
	.divider {
		width: 1px;
		height: 18px;
		background: var(--border-default);
	}
	.chips {
		display: flex;
		align-items: center;
		gap: 8px;
		flex: 1;
	}
	.chip :global(.icon) {
		color: var(--icon-secondary);
	}
	.chip select {
		font-size: var(--text-14);
		font-weight: var(--weight-regular);
		color: var(--text-body);
		cursor: pointer;
	}
	.icon-btn {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-surface);
		color: var(--icon-primary);
		cursor: pointer;
	}
	.state {
		padding: 40px 20px;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
	}
	.empty {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 12px;
		padding: 80px 20px;
		text-align: center;
	}
	.tile {
		display: grid;
		place-items: center;
		width: 52px;
		height: 52px;
		border-radius: 14px;
		background: var(--bg-muted);
		color: var(--icon-secondary);
	}
	.e-title {
		margin: 0;
		font-size: 17px;
		font-weight: var(--weight-medium);
	}
	.e-text {
		margin: 0;
		max-width: 380px;
		color: var(--text-secondary);
	}
	.e-act {
		padding-top: 6px;
	}
	.group {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		height: 40px;
		padding: 0 20px;
		border: 0;
		border-bottom: 1px solid var(--border-default);
		background: var(--bg-muted);
		color: var(--text-primary);
		font-size: var(--text-14);
		text-align: left;
		cursor: pointer;
	}
	.group :global(.icon) {
		color: var(--icon-secondary);
	}
	.small13 {
		font-size: var(--text-13);
	}
	.emp-table {
		width: 100%;
		border-collapse: collapse;
		table-layout: fixed;
		background: var(--bg-surface);
	}
	.emp-table th {
		height: 38px;
		padding: 0 8px;
		text-align: left;
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
		border-bottom: 1px solid var(--border-subtle);
		white-space: nowrap;
	}
	.emp-table td {
		height: 48px;
		padding: 0 8px;
		border-bottom: 1px solid var(--border-subtle);
		white-space: nowrap;
		overflow: hidden;
	}
	.emp-table th:first-child,
	.emp-table td:first-child {
		padding-left: 20px;
	}
	.emp-table th:last-child,
	.emp-table td:last-child {
		padding-right: 20px;
		width: 56px !important;
	}
	.emp-table tbody tr {
		cursor: pointer;
	}
	.emp-table tbody tr:hover td {
		background: var(--bg-subtle);
	}
	.who {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		color: var(--text-primary);
		text-decoration: none;
	}
	.who:hover span {
		text-decoration: underline;
	}
	.cell {
		display: block;
	}
	.date {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		color: var(--text-body);
	}
	.date :global(.icon) {
		color: var(--icon-secondary);
	}
	.body {
		color: var(--text-body);
	}
	.warn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--status-yellow-text);
	}
	.act {
		text-align: right;
		overflow: visible !important;
	}
	.sr {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
	}
	.phone-list {
		padding: 0 16px 16px;
	}
	.phone-list .list-item {
		padding: 9px 14px;
	}
	@media (max-width: 760px) {
		.bar-a,
		.bar-b {
			min-height: 0;
			border-bottom: 0;
			padding-bottom: 0;
		}
		.bar-a {
			order: 1;
			padding-top: 12px;
		}
		.segs {
			width: 100%;
		}
		/* Phone: one segmented control, "Aktif 44 | Nonaktif 2" (Figma 10.2). */
		.segs {
			gap: 2px;
			padding: 2px;
			border: 1px solid var(--border-subtle);
			border-radius: var(--radius-md);
			background: var(--bg-muted);
		}
		.segs .segment :global(.icon) {
			display: none;
		}
		.segs .segment[aria-pressed] {
			height: 30px;
			border: 0;
			border-radius: var(--radius-sm);
			background: transparent;
			color: var(--text-secondary);
		}
		.segs .segment[aria-pressed='true'] {
			background: var(--bg-surface);
			color: var(--text-primary);
			box-shadow: var(--shadow-xs);
		}
		.segs .seg-count {
			font-size: inherit;
			color: inherit;
			font-weight: inherit;
		}
		.segs .segment {
			flex: 1;
			justify-content: center;
		}
		.bar-b {
			flex-direction: column;
			align-items: stretch;
		}
		.search-box {
			width: 100%;
			height: 38px;
			padding: 0 10px;
			gap: 8px;
		}
		.chips {
			display: none;
			flex-wrap: wrap;
		}
		.chips.open {
			display: flex;
		}
		.phone-list {
			padding-top: 12px;
		}
	}
</style>
