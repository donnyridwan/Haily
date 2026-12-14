<!-- /settings: the grouped section menu on phone; laptop goes straight to the first section. -->
<template>
	<div class="flex flex-col gap-4 py-3">
		<section v-for="g in settingsGroups" :key="g.label">
			<h2 class="px-4 pb-1 text-sm text-ink-gray-5">{{ t(g.label) }}</h2>
			<ul class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
				<li v-for="s in g.sections" :key="s.key">
					<RouterLink :to="s.href" class="flex items-center gap-3 px-4 py-3.5 text-base text-ink-gray-8 hover:bg-surface-gray-2">
						<Icon :name="s.icon" class="text-ink-gray-6" />
						<span class="flex-1">{{ t(s.label) }}</span>
						<Icon name="chevronRight" class="text-ink-gray-5" />
					</RouterLink>
				</li>
			</ul>
		</section>
	</div>
</template>

<script setup lang="ts">
import { RouterLink, useRouter } from 'vue-router';
import { Icon } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import { settingsGroups } from '#lib/settings/sections.js';
import { viewport } from '#lib/viewport.js';

if (!viewport.phone) useRouter().replace('/settings/business');
</script>
