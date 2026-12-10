<!--
  Admin attendance: daily recap (04.1–04.4), monthly recap (04.5), shift schedule (04.6–04.7).
  URL: ?view=daily&date=YYYY-MM-DD (notifications link here) · ?view=monthly&month=YYYY-MM · ?view=schedule&week=YYYY-MM-DD · &loc=<id>
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { get } from '#lib/api/client.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import PageHeader from '#lib/shell/PageHeader.svelte';
	import AdminDaily from '#lib/attendance/AdminDaily.svelte';
	import AdminMonthly from '#lib/attendance/AdminMonthly.svelte';
	import AdminSchedule from '#lib/attendance/AdminSchedule.svelte';
	import type { Location } from '#lib/attendance/types.js';

	const params = $derived(page.url.searchParams);
	const view = $derived.by(() => {
		const v = params.get('view');
		return v === 'monthly' || v === 'schedule' ? v : 'daily';
	});
	const valid = (v: string | null, re: RegExp) => (v && re.test(v) ? v : null);
	const date = $derived(valid(params.get('date'), /^\d{4}-\d{2}-\d{2}$/));
	const month = $derived(valid(params.get('month'), /^\d{4}-\d{2}$/));
	const week = $derived(valid(params.get('week'), /^\d{4}-\d{2}-\d{2}$/));
	const location = $derived(params.get('loc') ?? '');

	let locations = $state<Location[]>([]);
	onMount(() => {
		get<Location[]>('/locations')
			.then((l) => (locations = l))
			.catch(() => (locations = []));
	});

	function nav(changes: Record<string, string | null>) {
		const url = new URL(page.url.href);
		for (const [k, v] of Object.entries(changes)) {
			if (v === null || v === '') url.searchParams.delete(k);
			else url.searchParams.set(k, v);
		}
		goto(url.pathname + url.search, { replace: true, reset: false });
	}
	const onlocation = (v: string) => nav({ loc: v });
</script>

<PageHeader title={t('attendance.title')} />

{#if view === 'daily'}
	<AdminDaily {date} {location} {locations} tz={session.tz} onnav={(d) => nav({ date: d })} {onlocation} />
{:else if view === 'monthly'}
	<AdminMonthly {month} {location} {locations} tz={session.tz} onnav={(m) => nav({ month: m })} {onlocation} />
{:else}
	<AdminSchedule {week} {location} {locations} tz={session.tz} onnav={(w) => nav({ week: w })} {onlocation} />
{/if}
