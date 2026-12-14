<!-- Component gallery (/dev/components): frappe-ui building blocks and HAILY's own, in both themes and languages. -->
<template>
	<main class="mx-auto flex max-w-5xl flex-col gap-8 px-4 py-6 pb-16">
		<header class="flex flex-wrap items-end justify-between gap-4">
			<div class="flex flex-col gap-1">
				<RouterLink to="/" class="inline-flex items-center gap-1.5 text-sm text-ink-gray-5"><Icon name="arrowLeft" :size="14" />{{ t('gallery.back_home') }}</RouterLink>
				<h1 class="text-2xl-semibold text-ink-gray-9">{{ t('gallery.title') }}</h1>
				<p class="text-p-base text-ink-gray-5">{{ t('gallery.lead') }}</p>
			</div>
			<div class="flex flex-wrap gap-2">
				<LanguageSwitcher />
				<ThemeSwitcher />
			</div>
		</header>

		<section class="flex flex-col gap-3">
			<h2 class="text-lg-semibold text-ink-gray-8">{{ t('gallery.buttons') }}</h2>
			<div class="grid grid-cols-[max-content_repeat(3,max-content)] items-center gap-3">
				<span></span>
				<span v-for="size in SIZES" :key="size" class="text-xs text-ink-gray-5">{{ t(`gallery.size_${size}`) }}</span>
				<template v-for="variant in VARIANTS" :key="variant">
					<span class="text-sm text-ink-gray-6">{{ t(`gallery.variant_${variant}`) }}</span>
					<Button v-for="size in SIZES" :key="size" :variant="variant" :size="size" :label="t('common.button')" />
				</template>
				<span class="text-sm text-ink-gray-6">{{ t('gallery.variant_danger') }}</span>
				<Button v-for="size in SIZES" :key="size" variant="solid" theme="red" :size="size" :label="t('common.button')" />
			</div>
			<div class="flex flex-wrap gap-2">
				<Button variant="solid" :label="t('common.save')"><template #prefix><Icon name="plus" /></template></Button>
				<Button :label="t('common.continue')"><template #suffix><Icon name="chevronDown" /></template></Button>
				<Button variant="solid" disabled :label="t('common.save')" />
				<Button variant="solid" loading :label="t('common.save')" />
			</div>
		</section>

		<section class="flex flex-col gap-3">
			<h2 class="text-lg-semibold text-ink-gray-8">{{ t('gallery.badges') }}</h2>
			<div class="flex flex-wrap gap-2">
				<StatusBadge v-for="b in BADGES" :key="b.key" :tone="b.tone" :label="t(b.key)" />
			</div>
			<div class="flex flex-wrap gap-6 text-base text-ink-gray-7">
				<span>{{ t('gallery.sample_amount') }}: <span class="font-mono">{{ formatRupiah(4350000) }}</span></span>
				<span>{{ t('gallery.sample_time') }}: <span class="font-mono">{{ formatTime(SAMPLE_TIME, 'Asia/Jakarta') }}</span></span>
			</div>
		</section>

		<section class="flex flex-col gap-3">
			<h2 class="text-lg-semibold text-ink-gray-8">{{ t('gallery.inputs') }}</h2>
			<div class="grid gap-4 md:grid-cols-3">
				<TextInput v-model="text" :label="t('gallery.sample_user')" />
				<div class="flex flex-col gap-1.5">
					<span class="text-xs text-ink-gray-5">{{ t('gallery.sample_amount') }}</span>
					<MoneyInput v-model="amount" :label="t('gallery.sample_amount')" />
				</div>
				<TextInput v-model="date" type="date" :label="t('common.pick_date')" />
			</div>
			<div class="flex items-center gap-4">
				<Avatar :name="t('gallery.sample_user')" size="lg" />
				<Avatar :name="t('gallery.sample_business')" size="lg" />
			</div>
		</section>

		<section class="flex flex-col gap-3">
			<h2 class="text-lg-semibold text-ink-gray-8">{{ t('gallery.dialogs') }}</h2>
			<div><Button :label="t('gallery.open_dialog')" @click="open = true" /></div>
			<Modal v-model:open="open" :title="t('gallery.dialogs')" :description="t('gallery.lead')">
				<p class="text-p-base text-ink-gray-7">{{ t('gallery.dialog_text') }}</p>
				<template #actions="{ close }">
					<div class="flex justify-end gap-2">
						<Button :label="t('common.cancel')" @click="close" />
						<Button variant="solid" :label="t('common.save')" @click="close" />
					</div>
				</template>
			</Modal>
			<div class="rounded-lg border border-outline-gray-2"><Empty :title="t('gallery.empty_title')" :text="t('gallery.empty_text')" /></div>
		</section>

		<section class="flex flex-col gap-3">
			<h2 class="flex items-center gap-2 text-lg-semibold text-ink-gray-8">{{ t('gallery.icons') }} <span class="font-mono text-sm text-ink-gray-5">{{ iconNames.length }}</span></h2>
			<ul class="grid grid-cols-[repeat(auto-fill,minmax(120px,1fr))] gap-2">
				<li v-for="name in iconNames" :key="name" class="flex items-center gap-2 rounded border border-outline-gray-1 px-2 py-2 text-ink-gray-7">
					<Icon :name="name" :size="18" />
					<code class="truncate text-xs text-ink-gray-5">{{ name }}</code>
				</li>
			</ul>
		</section>
	</main>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { RouterLink } from 'vue-router';
import { Button, TextInput } from 'frappe-ui';
import { Avatar, Empty, Icon, LanguageSwitcher, Modal, MoneyInput, StatusBadge, ThemeSwitcher, iconNames, type BadgeTone } from '#lib/components/index.js';
import { formatRupiah, formatTime, t } from '#lib/i18n/index.js';

const VARIANTS = ['solid', 'subtle', 'outline', 'ghost'] as const;
const SIZES = ['sm', 'md', 'lg'] as const;
const BADGES: { tone: BadgeTone; key: string }[] = [
	{ tone: 'green', key: 'status.present' },
	{ tone: 'red', key: 'status.absent' },
	{ tone: 'amber', key: 'status.pending' },
	{ tone: 'blue', key: 'status.leave' },
	{ tone: 'gray', key: 'status.day_off' },
	{ tone: 'amber', key: 'status.late' },
	{ tone: 'red', key: 'status.rejected' },
	{ tone: 'green', key: 'status.approved' }
];
const SAMPLE_TIME = new Date(Date.UTC(2026, 11, 10, 1, 0));
const open = ref(false);
const text = ref('');
const amount = ref(4350000);
const date = ref('2026-12-14');
</script>
