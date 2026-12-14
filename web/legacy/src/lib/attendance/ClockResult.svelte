<!-- 09.09 clock-in recorded, or 09.10 recorded with a flag (off-site, no location, low accuracy). -->
<script lang="ts">
	import { ApiError, post } from '#lib/api/client.js';
	import { Badge, Button, Icon, MapView, toast } from '#lib/components/index.js';
	import { formatClock, formatDate, isoDate } from '#lib/format.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { formatMeters } from './clock.js';
	import { hours } from './week.js';
	import type { AttendanceRecord, ClockResult, Today } from './types.js';

	let {
		result,
		today,
		action,
		photoUrl,
		name
	}: { result: ClockResult; today: Today; action: 'in' | 'out'; photoUrl: string | null; name: string } = $props();

	let saved = $state<AttendanceRecord | null>(null);
	const rec = $derived(saved ?? result.record);
	const savedNote = $derived(action === 'in' ? rec.in_note : rec.out_note);
	let note = $state('');
	let busy = $state(false);
	let error = $state('');

	// A flagged clock-in can carry the employee's explanation for the admin (04.2).
	async function saveNote(e: SubmitEvent) {
		e.preventDefault();
		if (!note.trim()) return;
		busy = true;
		error = '';
		try {
			saved = await post<AttendanceRecord>('/me/clock/note', { record_id: rec.id, action, note: note.trim() });
			toast.show(t('clock.note.saved'));
		} catch (err) {
			error = tError(err instanceof ApiError ? err.code : null);
		} finally {
			busy = false;
		}
	}
	const tz = $derived(today.timezone);
	const at = $derived(action === 'in' ? rec.in_at : rec.out_at);
	const flags = $derived(result.flags);
	const outside = $derived(flags.includes('outside'));
	const flagged = $derived(flags.length > 0);
	const place = $derived(today.location);
	const distance = $derived(result.distance_m === null ? null : formatMeters(result.distance_m, i18n.locale));
	const lat = $derived(action === 'in' ? rec.in_lat : rec.out_lat);
	const lng = $derived(action === 'in' ? rec.in_lng : rec.out_lng);

	const title = $derived(
		flagged
			? t(action === 'in' ? (outside ? 'clock.result.outside_title' : 'clock.result.flag_title') : outside ? 'clock.result.out_outside_title' : 'clock.result.out_flag_title')
			: t(action === 'in' ? 'clock.result.in' : 'clock.result.out')
	);
	const subtitle = $derived.by(() => {
		if (outside && distance) return t('clock.result.outside_text', { distance, place: place.name });
		if (flagged) return t('clock.result.flag_text', { flags: flags.map((f) => t(`flag.${f}`)).join(', ') });
		if (action === 'in')
			return rec.late_minutes > 0 ? t('clock.result.late', { n: rec.late_minutes, name }) : t('clock.result.on_time', { name });
		return rec.early_minutes > 0 ? t('clock.result.early', { n: rec.early_minutes, name }) : t('clock.result.out_text', { name });
	});
	const badge = $derived.by(() => {
		if (action === 'in') return rec.late_minutes > 0 ? { tone: 'yellow' as const, key: 'status.late' } : { tone: 'green' as const, key: 'status.present' };
		return rec.early_minutes > 0 ? { tone: 'yellow' as const, key: 'status.early_leave' } : { tone: 'green' as const, key: 'me_home.done' };
	});
	const shift = $derived(
		today.plan.kind === 'shift'
			? `${today.plan.shift_name ?? ''} ${hours(today.plan.schedule, i18n.locale)}`
			: today.plan.kind === 'default'
				? `${t('me_home.work_hours')} ${hours(today.plan.schedule, i18n.locale)}`
				: t('me_home.day_off')
	);
</script>

<div class="screen">
	<span class="badge-icon" data-flag={flagged ? 'true' : undefined} aria-hidden="true">
		<Icon name={flagged ? 'triangle' : 'check'} size={26} />
	</span>
	<h2 class="title">{title}</h2>
	<p class="sub">{subtitle}</p>

	<div class="card summary">
		{#if photoUrl}<img class="thumb" src={photoUrl} alt={t('clock.result.photo_alt')} />{:else}<span class="thumb"><Icon name="cameraOff" size={18} /></span>{/if}
		<span class="when">
			<span class="time">{formatClock(at, tz)}</span>
			<span class="hint">{t('clock.result.date_line', { date: formatDate(at ? isoDate(new Date(at), tz) : today.work_date, { weekday: true }) })}</span>
		</span>
		<Badge tone={badge.tone} label={t(badge.key)} />
	</div>

	{#if outside && lat !== null && lng !== null && place.lat !== null && place.lng !== null}
		<MapView
			lat={place.lat}
			lng={place.lng}
			radius={place.radius_m}
			height={150}
			zoom={(result.distance_m ?? 0) > 250 ? 15 : 16}
			pins={[{ lat, lng, tone: 'red' }]}
		/>
	{/if}

	<dl class="card rows">
		<div><dt>{t('clock.result.location')}</dt><dd>{place.name}</dd></div>
		{#if distance}
			<div><dt>{t('clock.result.distance')}</dt><dd>{t(outside ? 'clock.result.outside' : 'clock.result.inside', { distance })}</dd></div>
		{/if}
		<div><dt>{t('clock.result.shift')}</dt><dd>{shift}</dd></div>
		<div>
			<dt>{t('clock.result.photo')}</dt>
			<dd>{t((action === 'in' ? rec.has_in_photo : rec.has_out_photo) ? 'clock.result.photo_saved' : 'clock.result.photo_none')}</dd>
		</div>
	</dl>

	{#if flagged}
		{#if savedNote}
			<div class="card note-saved">
				<span class="hint">{t('clock.note.label')}</span>
				<span>{savedNote}</span>
			</div>
		{:else}
			<form class="card note-form" onsubmit={saveNote}>
				<label class="label" for="clock-note">{t('clock.note.label')}</label>
				<textarea id="clock-note" class="textarea" maxlength="300" placeholder={t('clock.note.placeholder')} bind:value={note} aria-invalid={error ? 'true' : undefined}></textarea>
				{#if error}<span class="field-error" role="alert">{error}</span>{/if}
				<Button type="submit" size="md" variant="secondary" disabled={busy || !note.trim()}>{t('clock.note.send')}</Button>
			</form>
		{/if}
	{/if}

	<span class="spacer"></span>
	<Button size="lg" full variant={flagged ? 'primary' : 'secondary'} href="/me">{t('clock.result.back_home')}</Button>
</div>

<style>
	.screen {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: 14px;
		padding: 48px 16px 16px;
		text-align: center;
	}
	.badge-icon {
		align-self: center;
		display: grid;
		place-items: center;
		width: 56px;
		height: 56px;
		border-radius: 50%;
		background: var(--bg-inverse);
		color: var(--icon-inverse);
	}
	.badge-icon[data-flag] {
		background: var(--status-yellow-bg);
		color: var(--status-yellow-text);
	}
	.title {
		margin: 0;
		font-size: 22px;
		line-height: 1.3;
		font-weight: var(--weight-medium);
	}
	.sub {
		margin: 0;
		color: var(--text-secondary);
	}
	.summary {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px;
		text-align: left;
	}
	.thumb {
		width: 52px;
		height: 52px;
		flex: none;
		border-radius: var(--radius-md);
		object-fit: cover;
		background: var(--bg-muted);
		display: grid;
		place-items: center;
		color: var(--icon-secondary);
	}
	.when {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}
	.time {
		font-family: var(--font-mono);
		font-size: 22px;
		line-height: 1.2;
	}
	.rows {
		margin: 0;
		text-align: left;
	}
	.rows div {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		min-height: 42px;
		padding: 0 14px;
	}
	.rows div + div {
		border-top: 1px solid var(--border-subtle);
	}
	dt {
		color: var(--text-secondary);
	}
	dd {
		margin: 0;
		text-align: right;
	}
	.note-form,
	.note-saved {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px;
		text-align: left;
	}
	.textarea {
		height: 72px;
	}
</style>
