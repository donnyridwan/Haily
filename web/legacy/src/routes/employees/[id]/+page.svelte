<!--
  Employee profile (03.5–03.11): band with actions, tabs (personal info, documents
  & contract, warnings) and a side column with leave, account and attendance.
-->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { del, get, patch, post, qs, upload } from '#lib/api/client.js';
	import { Avatar, Badge, Button, Dialog, Empty, Icon, toast } from '#lib/components/index.js';
	import AssetsCard from '#lib/employees/AssetsCard.svelte';
	import OffboardDialog from '#lib/employees/OffboardDialog.svelte';
	import EditEmployeePanel from '#lib/employees/EditEmployeePanel.svelte';
	import IssueWarningDialog from '#lib/employees/IssueWarningDialog.svelte';
	import { accountBadge, createLink, docTypeLabel, errorOf, formatMoment, monthName, today, tsDate, typeLabel, typeTone } from '#lib/employees/labels.js';
	import LinkDialog from '#lib/employees/LinkDialog.svelte';
	import { contractState, firstName, formatPhone, latestContractEnd, maskAccount, nextWarningLevel, overtimeMinutes } from '#lib/employees/logic.js';
	import Menu, { type MenuItem } from '#lib/employees/Menu.svelte';
	import ProfileCard from '#lib/employees/ProfileCard.svelte';
	import type { Balance, DocumentRow, EmployeeDetail, LinkCreated, Location, MonthView, OvertimeRow, WarningRow } from '#lib/employees/types.js';
	import UploadDocumentDialog from '#lib/employees/UploadDocumentDialog.svelte';
	import WarningCard from '#lib/employees/WarningCard.svelte';
	import { formatDate, formatDuration, formatRange } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';

	const id = $derived(Number(page.params.id));
	const tab = $derived(page.url.searchParams.get('tab') ?? 'data');

	let emp = $state<EmployeeDetail | null>(null);
	let docs = $state<DocumentRow[]>([]);
	let warnings = $state<WarningRow[]>([]);
	let balance = $state<{ year: number; balance: Balance } | null>(null);
	let month = $state<MonthView | null>(null);
	let overtime = $state<OvertimeRow[]>([]);
	let locations = $state<Location[]>([]);
	let loadError = $state<string | null>(null);
	let photoVersion = $state(0);

	let editOpen = $state(false);
	let leaveOpen = $state(false);
	let leaveQuota = $state(12);
	let leaveError = $state<string | null>(null);
	let linkOpen = $state(false);
	let link = $state<LinkCreated | null>(null);
	let deactivateOpen = $state(false);
	let uploadOpen = $state(false);
	let warnOpen = $state(false);
	let deleting = $state<DocumentRow | null>(null);
	let deleteOpen = $state(false);
	let photoInput = $state<HTMLInputElement>();

	async function loadEmployee() {
		try {
			emp = await get<EmployeeDetail>(`/employees/${id}`);
			loadError = null;
		} catch (err) {
			loadError = errorOf(err).code;
		}
	}
	const loadDocs = async () => (docs = await get<DocumentRow[]>(`/employees/${id}/documents`).catch(() => docs));
	const loadWarnings = async () => (warnings = await get<WarningRow[]>(`/employees/${id}/warnings`).catch(() => warnings));
	const loadBalance = async () => (balance = await get<{ year: number; balance: Balance }>(`/employees/${id}/leave-balance`).catch(() => null));

	$effect(() => {
		const eid = id;
		emp = null;
		docs = [];
		warnings = [];
		balance = null;
		month = null;
		loadEmployee();
		loadDocs();
		loadWarnings();
		loadBalance();
		get<MonthView>(`/attendance/employee/${eid}`)
			.then((m) => (month = m))
			.catch(() => {});
		get<{ rows: OvertimeRow[] }>(`/requests${qs({ employee_id: eid, kind: 'overtime', status: 'approved', limit: 500 })}`)
			.then((r) => (overtime = r.rows))
			.catch(() => (overtime = []));
		get<Location[]>('/locations')
			.then((l) => (locations = l))
			.catch(() => {});
	});

	const now = today();
	const photo = $derived(emp?.has_photo ? `/api/v1/employees/${id}/photo?v=${photoVersion}` : null);
	const contractEnd = $derived(latestContractEnd(docs));
	const contract = $derived(contractState(contractEnd, now));
	const activeWarning = $derived(warnings.filter((w) => w.active).sort((a, b) => b.level - a.level)[0]);
	const lastIn = $derived(month?.days.find((d) => d.record?.in_at)?.record?.in_at ?? null);
	const otMinutes = $derived(month ? overtimeMinutes(overtime, `${month.year}-${String(month.month).padStart(2, '0')}`) : 0);
	const first = $derived(firstName(emp?.name ?? ''));

	function tabHref(key: string) {
		return key === 'data' ? `/employees/${id}` : `/employees/${id}?tab=${key}`;
	}

	async function showLink() {
		if (!emp) return;
		try {
			link = await createLink(emp.user_id, emp.has_password ? 'reset' : 'invite');
			linkOpen = true;
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
	}

	async function reactivate() {
		try {
			await post(`/employees/${id}/reactivate`);
			toast.show(t('employees.detail.reactivated'));
			loadEmployee();
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
	}

	async function uploadPhoto(file: File | undefined) {
		if (!file) return;
		try {
			await upload(`/employees/${id}/photo`, { file });
			await loadEmployee();
			photoVersion++;
			toast.show(t('employees.detail.photo_saved'));
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
		if (photoInput) photoInput.value = '';
	}

	/** `null` drops the override so the business default applies again. */
	async function saveLeave(e: SubmitEvent | null, quota: number | null = Number(leaveQuota)) {
		e?.preventDefault();
		leaveError = null;
		try {
			await patch(`/employees/${id}`, { leave_quota: quota });
			leaveOpen = false;
			toast.show(t('employees.detail.saved'));
			loadEmployee();
			loadBalance();
		} catch (err) {
			leaveError = errorOf(err).code;
		}
	}

	async function deleteDoc() {
		if (!deleting) return;
		try {
			await del(`/documents/${deleting.id}`);
			toast.show(t('employees.docs.deleted'));
			deleteOpen = false;
			loadDocs();
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
	}

	const menu = $derived.by((): MenuItem[] => {
		if (!emp) return [];
		const items: MenuItem[] = [{ label: t('employees.menu.photo'), icon: 'camera', onclick: () => photoInput?.click() }];
		if (emp.active) {
			items.push({ label: t(emp.has_password ? 'employees.menu.reset' : 'employees.menu.invite'), icon: emp.has_password ? 'key' : 'link', onclick: showLink });
			if (emp.exit_date) items.push({ label: t('employees.menu.cancel_offboard'), icon: 'x', onclick: cancelOffboard });
			else items.push({ label: t('employees.menu.offboard'), icon: 'userX', danger: true, onclick: () => (deactivateOpen = true) });
		} else {
			items.push({ label: t('employees.menu.reactivate'), icon: 'refresh', onclick: reactivate });
		}
		return items;
	});

	async function cancelOffboard() {
		try {
			await post(`/employees/${id}/offboard/cancel`, {});
			toast.show(t('employees.offboard.cancelled'));
			loadEmployee();
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
	}

	function validity(d: DocumentRow): string {
		if (d.contract_start && d.contract_end) return formatRange(d.contract_start, d.contract_end);
		if (d.contract_end) return t('employees.contract_until', { date: formatDate(d.contract_end) });
		return formatDate(d.contract_start);
	}
</script>

<PageHeader title={emp?.name ?? t('employees.title')} back="/employees" crumb={t('employees.title')} />

<input bind:this={photoInput} type="file" accept="image/jpeg,image/png,image/webp" hidden onchange={(e) => uploadPhoto(e.currentTarget.files?.[0])} />

{#if loadError}
	<Empty icon="userX" title={loadError === 'common.not_found' ? t('employees.detail.not_found') : tError(loadError)}>
		<Button variant="secondary" size="md" href="/employees">{t('common.back')}</Button>
	</Empty>
{:else if !emp}
	<p class="state hint">{t('common.loading')}</p>
{:else}
	{@const acct = accountBadge(emp)}
	<div class="band">
		<button type="button" class="avatar-btn" aria-label={t('employees.detail.photo_change')} onclick={() => photoInput?.click()}>
			<Avatar name={emp.name} src={photo} size={56} />
			<span class="cam"><Icon name="camera" size={12} /></span>
		</button>
		<div class="who">
			<p class="name">{emp.name}</p>
			<div class="info">
				<span class="muted">{emp.position} · {emp.location_name}</span>
				<Badge tone={typeTone(emp.employment_type)} label={typeLabel(emp.employment_type)} />
				{#if activeWarning}
					<Badge tone="yellow" label={t('employees.warnings.active_badge', { n: activeWarning.level })} />
				{:else}
					<Badge tone={acct.tone} label={acct.label} />
				{/if}
			</div>
		</div>
		<div class="band-act">
			<Button variant="secondary" size="md" icon="edit" onclick={() => (editOpen = true)}>{t('employees.detail.edit')}</Button>
			<Menu boxed label={t('employees.detail.more')} items={menu} />
		</div>
	</div>

	{#if emp.active && emp.exit_date}
		<div class="inactive">
			<p class="note">
				<Icon name="userX" size={15} />
				<span>{t('employees.offboard.banner', { date: formatDate(emp.exit_date), reason: emp.exit_reason ? t(`employees.exit_reason.${emp.exit_reason}`) : '' })}</span>
			</p>
			<Button variant="secondary" size="md" icon="x" onclick={cancelOffboard}>{t('employees.menu.cancel_offboard')}</Button>
		</div>
	{/if}
	{#if !emp.active}
		<div class="inactive">
			<p class="note">
				<Icon name="userX" size={15} />
				<span>
					{t('employees.detail.inactive_note', { date: formatDate(emp.deactivated_at) })}
					{#if emp.deactivation_reason}{t('employees.detail.inactive_reason', { reason: emp.deactivation_reason })}{/if}
				</span>
			</p>
			<Button variant="secondary" size="md" icon="refresh" onclick={reactivate}>{t('employees.menu.reactivate')}</Button>
		</div>
	{/if}

	<nav class="toolbar tabs" aria-label={t('employees.title')}>
		<a class="segment" href={tabHref('data')} aria-current={tab === 'data' ? 'page' : undefined}><Icon name="user" size={14} />{t('employees.detail.tab_data')}</a>
		<a class="segment" href={tabHref('docs')} aria-current={tab === 'docs' ? 'page' : undefined}
			><Icon name="folder" size={14} />{t('employees.detail.tab_docs')}<span class="seg-count">{docs.length}</span></a
		>
		<a class="segment" href={tabHref('warnings')} aria-current={tab === 'warnings' ? 'page' : undefined}
			><Icon name="flag" size={14} />{t('employees.detail.tab_warnings')}<span class="seg-count">{warnings.length}</span></a
		>
		<a class="segment" href={tabHref('assets')} aria-current={tab === 'assets' ? 'page' : undefined}><Icon name="layers" size={14} />{t('employees.detail.tab_assets')}</a>
	</nav>

	<div class="cols">
		<div class="main-col" class:fill={tab === 'data'}>
			{#if tab === 'assets'}
				<AssetsCard employeeId={emp.id} />
			{:else if tab === 'docs'}
				{#if emp.active && contract && (contract.ended || contract.days <= 60)}
					<p class="note" data-tone="yellow">
						<Icon name="triangle" size={15} />
						<span>
							{contract.ended
								? t('employees.docs.contract_ended_notice', { date: formatDate(contractEnd) })
								: t('employees.docs.contract_notice', { date: formatDate(contractEnd), n: contract.days })}
						</span>
					</p>
				{/if}
				<ProfileCard icon="folder" title={t('employees.docs.title')} count={docs.length} flush>
					{#snippet right()}
						<Button size="sm" icon="upload" onclick={() => (uploadOpen = true)}>{t('employees.docs.upload')}</Button>
					{/snippet}
					{#if docs.length === 0}
						<Empty icon="folder" title={t('employees.docs.empty')} text={t('employees.docs.empty_text')} />
					{:else}
						<table class="table docs">
							<thead>
								<tr>
									<th>{t('employees.docs.col_doc')}</th>
									<th style:width="115px">{t('employees.docs.col_type')}</th>
									<th style:width="175px">{t('employees.docs.col_valid')}</th>
									<th style:width="115px">{t('employees.docs.col_uploaded')}</th>
									<th style:width="76px"><span class="sr">{t('employees.detail.more')}</span></th>
								</tr>
							</thead>
							<tbody>
								{#each docs as d (d.id)}
									{@const isLatest = d.doc_type === 'contract' && d.contract_end === contractEnd}
									<tr>
										<td>
											<a class="doc" href="/api/v1/documents/{d.id}/file" download>
												<Icon name={d.mime.startsWith('image/') ? 'image' : 'file'} size={14} />
												<span class="ellipsis">{d.title || d.file_name}</span>
											</a>
											{#if d.note}<span class="small muted note-line">{d.note}</span>{/if}
										</td>
										<td data-label={t('employees.docs.col_type')} class="body">{docTypeLabel(d.doc_type)}</td>
										<td data-label={t('employees.docs.col_valid')}>
											{#if d.contract_start || d.contract_end}
												<span class="valid">{validity(d)}</span>
												{#if isLatest && contract && emp.active}
													<span class="small muted">{contract.ended ? t('employees.docs.ended') : t('employees.docs.ends_in', { n: contract.days })}</span>
												{/if}
											{:else}
												<span class="tertiary">–</span>
											{/if}
										</td>
										<td data-label={t('employees.docs.col_uploaded')} class="muted">{formatDate(tsDate(d.created_at))}</td>
										<td class="acts">
											<a class="ghost" href="/api/v1/documents/{d.id}/file" download aria-label={t('employees.docs.download', { name: d.file_name })}><Icon name="download" size={15} /></a>
											<Menu
												label={t('employees.docs.menu', { name: d.file_name })}
												items={[{ label: t('common.delete'), icon: 'trash', danger: true, onclick: () => ((deleting = d), (deleteOpen = true)) }]}
											/>
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					{/if}
				</ProfileCard>
			{:else if tab === 'warnings'}
				<div class="w-head">
					<h2 class="w-title">{t('employees.warnings.history')}</h2>
					<span class="spacer"></span>
					<Button size="md" icon="flag" onclick={() => (warnOpen = true)}>{t('employees.warnings.issue')}</Button>
				</div>
				{#if warnings.length === 0}
					<div class="card"><Empty icon="flag" title={t('employees.warnings.empty')} text={t('employees.warnings.empty_text')} /></div>
				{:else}
					{#each warnings as w (w.id)}<WarningCard {w} />{/each}
				{/if}
				<p class="note info-note"><Icon name="info" size={15} /><span>{t('employees.warnings.note', { name: first })}</span></p>
			{:else}
				<ProfileCard icon="building" title={t('employees.detail.work')}>
					<dl class="kv">
						<dt>{t('employees.detail.employee_no')}</dt>
						<dd>{emp.employee_no || '–'}</dd>
						<dt>{t('employees.detail.position')}</dt>
						<dd>{emp.position}</dd>
						<dt>{t('employees.detail.location')}</dt>
						<dd>{emp.location_name}</dd>
						<dt>{t('employees.detail.join_date')}</dt>
						<dd>{formatDate(emp.join_date, { long: true })}</dd>
						{#if emp.probation_end}
							<dt>{t('employees.detail.probation_end')}</dt>
							<dd>{formatDate(emp.probation_end, { long: true })}</dd>
						{/if}
						<dt>{t('employees.detail.type')}</dt>
						<dd>{contractEnd ? t('employees.detail.type_until', { type: typeLabel(emp.employment_type), date: formatDate(contractEnd, { long: true }) }) : typeLabel(emp.employment_type)}</dd>
					</dl>
				</ProfileCard>
				<ProfileCard icon="user" title={t('employees.detail.personal')}>
					<dl class="kv">
						<dt>{t('employees.detail.phone')}</dt>
						<dd>{formatPhone(emp.phone) || '–'}</dd>
						{#if emp.email}
							<dt>{t('employees.detail.email')}</dt>
							<dd>{emp.email}</dd>
						{/if}
						<dt>{t('employees.detail.birth_date')}</dt>
						<dd>{formatDate(emp.birth_date, { long: true })}</dd>
						<dt>{t('employees.detail.address')}</dt>
						<dd>{emp.address || '–'}</dd>
						<dt>{t('employees.detail.emergency')}</dt>
						<dd>{[emp.emergency_name, emp.emergency_phone].filter(Boolean).join(' · ') || '–'}</dd>
						<dt>{t('employees.detail.bank')}</dt>
						<dd>
							{[[emp.bank_name, maskAccount(emp.bank_account)].filter(Boolean).join(' '), emp.bank_holder ? t('employees.detail.bank_holder', { name: emp.bank_holder }) : '']
								.filter(Boolean)
								.join(' · ') || '–'}
						</dd>
					</dl>
				</ProfileCard>
			{/if}
		</div>

		<aside class="side-col">
			<ProfileCard icon="sun" title={t('employees.detail.leave_title', { year: balance?.year ?? now.slice(0, 4) })}>
				{#snippet right()}
					<button type="button" class="link-btn" onclick={() => ((leaveQuota = emp?.leave_quota_effective ?? 12), (leaveError = null), (leaveOpen = true))}>
						{t('employees.detail.leave_edit')}<Icon name="chevronRight" size={14} />
					</button>
				{/snippet}
				{#if balance}
					{@const b = balance.balance}
					<div class="big-row"><span class="big">{b.remaining}</span><span class="hint">{t('employees.detail.leave_of', { n: b.quota })}</span></div>
					<div class="bar" role="presentation"><span style:width="{b.quota > 0 ? Math.max(0, Math.min(100, (b.remaining / b.quota) * 100)) : 0}%"></span></div>
					<span class="small muted">{t('employees.detail.leave_caption', { used: b.used, date: formatDate(`${balance.year + 1}-01-01`) })}</span>
					{#if b.pending > 0}<span class="small muted">{t('employees.detail.leave_pending', { n: b.pending })}</span>{/if}
				{:else}
					<span class="hint">{t('common.loading')}</span>
				{/if}
			</ProfileCard>

			<ProfileCard icon="smartphone" title={t('employees.detail.account')}>
				<dl class="kv kv-side">
					<dt>{t('employees.detail.account_status')}</dt>
					<dd><Badge tone={acct.tone} label={acct.label} /></dd>
					<dt>{t('employees.detail.signs_in_with')}</dt>
					<dd>{formatPhone(emp.phone) || emp.email || '–'}</dd>
					<dt>{t('employees.detail.last_clock_in')}</dt>
					<dd>{lastIn ? formatMoment(lastIn) : '–'}</dd>
				</dl>
				{#if emp.active}
					<Button variant="secondary" size="md" full icon={emp.has_password ? 'key' : 'link'} onclick={showLink}>
						{t(emp.has_password ? 'employees.detail.reset_password' : 'employees.detail.new_invite')}
					</Button>
				{/if}
			</ProfileCard>

			<ProfileCard icon="clock" title={t('employees.detail.attendance_title', { month: month ? monthName(month.month) : '' })} flush>
				<div class="stats">
					<div><span class="stat">{month ? month.counts.present + month.counts.late : '–'}</span><span class="small muted">{t('employees.detail.present')}</span></div>
					<div><span class="stat">{month?.counts.late ?? '–'}</span><span class="small muted">{t('employees.detail.late')}</span></div>
					<div><span class="stat">{month?.counts.alfa ?? '–'}</span><span class="small muted">{t('employees.detail.unexcused')}</span></div>
					<div>
						<span class="stat">{otMinutes === 0 ? '0' : otMinutes % 60 === 0 ? t('employees.detail.overtime_value', { h: otMinutes / 60 }) : formatDuration(otMinutes)}</span>
						<span class="small muted">{t('employees.detail.overtime')}</span>
					</div>
				</div>
			</ProfileCard>
		</aside>
	</div>

	<EditEmployeePanel bind:open={editOpen} employee={emp} {locations} onsaved={loadEmployee} />
	<OffboardDialog bind:open={deactivateOpen} employee={emp} ondone={loadEmployee} />
	<UploadDocumentDialog bind:open={uploadOpen} employee={emp} onuploaded={loadDocs} />
	<IssueWarningDialog bind:open={warnOpen} employee={emp} level={nextWarningLevel(warnings)} onissued={loadWarnings} />
	<LinkDialog bind:open={linkOpen} {link} name={emp.name} />

	<Dialog bind:open={leaveOpen} title={t('employees.detail.leave_dialog', { name: emp.name })} width={400}>
		<form id="leave-form" class="stack" onsubmit={saveLeave}>
			<label class="field">
				<span class="label">{t('employees.form.leave_quota')}</span>
				<input class="input" type="number" min="0" max="365" required bind:value={leaveQuota} aria-invalid={!!leaveError} />
				{#if emp.leave_quota === null}<span class="help">{t('employees.form.leave_quota_help', { n: emp.leave_quota_effective })}</span>
				{:else}<button type="button" class="link-btn" onclick={() => saveLeave(null, null)}>{t('employees.form.leave_quota_default')}</button>{/if}
				{#if leaveError}<span class="field-error" role="alert">{tError(leaveError)}</span>{/if}
			</label>
		</form>
		{#snippet footer()}
			<Button variant="secondary" size="md" onclick={() => (leaveOpen = false)}>{t('common.cancel')}</Button>
			<Button type="submit" form="leave-form" size="md">{t('common.save')}</Button>
		{/snippet}
	</Dialog>

	<Dialog bind:open={deleteOpen} title={t('employees.docs.delete_title')} width={420}>
		<p class="m0">{t('employees.docs.delete_text', { name: deleting?.file_name ?? '' })}</p>
		{#snippet footer()}
			<Button variant="secondary" size="md" onclick={() => (deleteOpen = false)}>{t('common.cancel')}</Button>
			<Button variant="danger" size="md" icon="trash" onclick={deleteDoc}>{t('common.delete')}</Button>
		{/snippet}
	</Dialog>
{/if}

<style>
	.state {
		padding: 40px 20px;
		text-align: center;
	}
	.band {
		display: flex;
		align-items: center;
		gap: 14px;
		padding: 20px 20px 16px;
		background: var(--bg-surface);
	}
	.avatar-btn {
		position: relative;
		padding: 0;
		border: 0;
		background: none;
		border-radius: 50%;
		cursor: pointer;
	}
	.cam {
		position: absolute;
		right: -2px;
		bottom: -2px;
		display: grid;
		place-items: center;
		width: 20px;
		height: 20px;
		border-radius: 50%;
		border: 1px solid var(--border-default);
		background: var(--bg-surface);
		color: var(--icon-secondary);
	}
	.who {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}
	.name {
		margin: 0;
		font-size: 20px;
		line-height: 28px;
		font-weight: var(--weight-medium);
	}
	.info {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px 10px;
	}
	.band-act {
		display: flex;
		gap: 8px;
		align-items: center;
	}
	.inactive {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 0 20px 16px;
	}
	.inactive .note {
		flex: 1;
		margin: 0;
	}
	.tabs {
		min-height: 52px;
		border-top: 0;
	}
	.segment {
		font-size: var(--text-14);
		font-weight: var(--weight-regular);
	}
	.segment :global(.icon) {
		color: var(--icon-secondary);
	}
	.segment[aria-current='page'] :global(.icon) {
		color: var(--icon-primary);
	}
	.seg-count {
		font-size: var(--text-13);
		color: var(--text-secondary);
	}
	.cols {
		display: grid;
		grid-template-columns: minmax(0, 1fr) 340px;
		gap: 16px;
		padding: 20px;
		align-items: stretch;
	}
	.main-col,
	.side-col {
		display: flex;
		flex-direction: column;
		gap: 16px;
		min-width: 0;
	}
	/* Figma 03.5: the last card of each column reaches the bottom (data tab only on the left). */
	.main-col.fill > :global(.card:last-child),
	.side-col > :global(.card:last-child) {
		flex: 1;
	}
	.note {
		margin: 0;
	}
	.info-note {
		background: var(--bg-subtle);
		border: 1px solid var(--border-subtle);
	}
	.note :global(.icon) {
		flex: none;
		margin-top: 1px;
	}
	.info-note :global(.icon) {
		color: var(--icon-secondary);
	}
	.kv {
		grid-template-columns: 150px 1fr;
	}
	.kv-side {
		grid-template-columns: 110px 1fr;
	}
	.link-btn {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		border: 0;
		background: none;
		color: var(--text-primary);
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		cursor: pointer;
	}
	.big-row {
		display: flex;
		align-items: baseline;
		gap: 6px;
	}
	.big {
		font-size: var(--text-28);
		line-height: var(--lh-28);
		font-weight: var(--weight-medium);
	}
	.bar {
		height: 6px;
		border-radius: 3px;
		background: var(--bg-muted);
		overflow: hidden;
	}
	.bar span {
		display: block;
		height: 100%;
		background: var(--chart-line);
	}
	.stats {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: 8px;
		padding: 14px 16px;
	}
	.stats div {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.stat {
		white-space: nowrap;
		font-size: var(--text-18);
		line-height: var(--lh-18);
		font-weight: var(--weight-medium);
	}
	.w-head {
		display: flex;
		align-items: center;
		min-height: 32px;
	}
	.w-title {
		margin: 0;
		font-size: 15px;
		font-weight: var(--weight-medium);
	}
	@media (min-width: 761px) {
		.docs {
			table-layout: fixed;
		}
		.docs td {
			height: 56px;
			white-space: nowrap;
			overflow: hidden;
			text-overflow: ellipsis;
		}
		.docs td.acts {
			overflow: visible;
		}
	}
	.doc {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		color: var(--text-primary);
		text-decoration: none;
	}
	.doc:hover span {
		text-decoration: underline;
	}
	.doc :global(.icon) {
		flex: none;
		color: var(--icon-secondary);
	}
	.note-line {
		display: block;
		margin: 2px 0 0 22px;
	}
	.body {
		color: var(--text-body);
	}
	.valid {
		display: block;
		white-space: nowrap;
	}
	.acts {
		text-align: right;
		white-space: nowrap;
	}
	.acts :global(.wrap) {
		vertical-align: middle;
	}
	.ghost {
		display: inline-grid;
		place-items: center;
		width: 29px;
		height: 28px;
		vertical-align: middle;
		border-radius: var(--radius-md);
		color: var(--icon-secondary);
	}
	.ghost:hover {
		background: var(--bg-muted);
	}
	.sr {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
	}
	.m0 {
		margin: 0;
	}
	@media (max-width: 1000px) {
		.cols {
			grid-template-columns: 1fr;
		}
	}
	@media (max-width: 760px) {
		.band {
			flex-wrap: wrap;
			padding: 16px;
		}
		.band-act {
			width: 100%;
		}
		.inactive {
			flex-direction: column;
			align-items: stretch;
			padding: 0 16px 16px;
		}
		.tabs {
			flex-wrap: nowrap;
			overflow-x: auto;
		}
		.cols {
			padding: 16px;
		}
		.kv {
			grid-template-columns: 110px 1fr;
		}
		.acts {
			text-align: left;
		}
	}
</style>
