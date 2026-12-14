<!--
  "Kehadiran 7 hari": on-time % per day as bars, each labelled with its number
  (not colour alone), and clocked-in per location. Plain divs, no chart library.
-->
<template>
	<section class="flex flex-1 flex-col overflow-hidden rounded-lg border border-outline-gray-2 bg-surface-base">
		<header class="flex h-12 items-center gap-2 border-b border-outline-gray-1 px-4">
			<Icon name="bars" class="text-ink-gray-6" />
			<h2 class="flex-1 text-base-medium text-ink-gray-8">{{ t('home.week_title') }}</h2>
			<span class="text-sm text-ink-gray-5">{{ range }}</span>
		</header>
		<div class="flex items-baseline gap-2.5 px-5 pt-4">
			<span class="text-6xl font-semibold text-ink-gray-8">{{ summary === null ? '–' : `${summary}%` }}</span>
			<span class="text-sm text-ink-gray-5">{{ t('home.on_time') }}</span>
		</div>
		<ol class="grid flex-1 grid-cols-7 gap-3.5 px-5 pb-3 pt-4" :aria-label="t('home.week_title')">
			<li v-for="b in bars" :key="b.date" class="flex flex-col gap-1.5">
				<span class="flex min-h-32 flex-1 flex-col justify-end gap-1">
					<span class="text-center font-mono text-2xs tabular-nums" :class="b.today ? 'text-ink-gray-8' : 'text-ink-gray-5'">{{ b.pct === null ? '–' : `${b.pct}%` }}</span>
					<!-- 85% at most: leaves room for the label above the tallest bar. -->
					<span class="block min-h-0.5 w-full rounded-t" :class="b.today ? 'bg-surface-gray-7' : 'bg-surface-gray-3'" :style="{ height: `${(b.pct ?? 0) * 0.85}%` }" />
				</span>
				<span class="text-center text-xs" :class="b.today ? 'font-medium text-ink-gray-8' : 'text-ink-gray-5'">{{ b.weekday }}</span>
			</li>
		</ol>
		<div v-if="locations.length > 1" class="flex flex-col gap-3 border-t border-outline-gray-1 px-5 pb-4 pt-3.5">
			<span class="text-sm text-ink-gray-5">{{ t('home.by_location') }}</span>
			<div v-for="l in locations" :key="l.id" class="flex flex-col gap-1.5">
				<div class="flex items-center gap-2">
					<Icon name="building" :size="14" class="text-ink-gray-5" />
					<span class="min-w-0 flex-1 truncate text-base text-ink-gray-8">{{ l.name }}</span>
					<span class="font-mono text-xs tabular-nums text-ink-gray-7">{{ l.clockedIn }}/{{ l.total }}</span>
				</div>
				<Progress :value="l.total ? (l.clockedIn * 100) / l.total : 0" size="sm" :aria-label="l.name" />
			</div>
		</div>
	</section>
</template>

<script setup lang="ts">
import { Progress } from 'frappe-ui';
import { Icon } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import type { Bar, LocationBar } from './types.js';

defineProps<{ bars: Bar[]; summary: number | null; range: string; locations: LocationBar[] }>();
</script>
