<!--
  Admin attendance: daily recap (04.1–04.4), monthly recap (04.5), shift schedule (04.6–04.7).
  URL: ?view=daily&date=YYYY-MM-DD (notifications link here) · ?view=monthly&month=YYYY-MM · ?view=schedule&week=YYYY-MM-DD · &loc=<id>
-->
<template>
	<PageHeader :title="t('attendance.title')" />
	<AdminDaily v-if="view === 'daily'" :date="param('date', DAY)" :location="location" :locations="locations" :tz="session.tz" @nav="(d) => nav({ date: d })" @location="(v) => nav({ loc: v })" />
	<AdminMonthly v-else-if="view === 'monthly'" :month="param('month', MONTH)" :location="location" :locations="locations" :tz="session.tz" @nav="(m) => nav({ month: m })" @location="(v) => nav({ loc: v })" />
	<AdminSchedule v-else :week="param('week', DAY)" :location="location" :locations="locations" :tz="session.tz" @nav="(w) => nav({ week: w })" @location="(v) => nav({ loc: v })" />
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { get } from '#lib/api/client.js';
import AdminDaily from '#lib/attendance/AdminDaily.vue';
import AdminMonthly from '#lib/attendance/AdminMonthly.vue';
import AdminSchedule from '#lib/attendance/AdminSchedule.vue';
import type { Location } from '#lib/attendance/types.js';
import { t } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const DAY = /^\d{4}-\d{2}-\d{2}$/;
const MONTH = /^\d{4}-\d{2}$/;
const route = useRoute();
const router = useRouter();

const one = (k: string) => {
	const v = route.query[k];
	return typeof v === 'string' ? v : null;
};
const param = (k: string, re: RegExp) => {
	const v = one(k);
	return v && re.test(v) ? v : null;
};
const view = computed(() => {
	const v = one('view');
	return v === 'monthly' || v === 'schedule' ? v : 'daily';
});
const location = computed(() => one('loc') ?? '');

const locations = ref<Location[]>([]);
get<Location[]>('/locations')
	.then((l) => (locations.value = l))
	.catch(() => (locations.value = []));

function nav(changes: Record<string, string>) {
	const query = { ...route.query };
	for (const [k, v] of Object.entries(changes)) {
		if (v) query[k] = v;
		else delete query[k];
	}
	router.replace({ query });
}
</script>
