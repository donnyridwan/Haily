<!--
  Header of every signed-in screen: back link or title, optional count, actions
  (default slot), and on phone the notifications bell (on laptop it is in the sidebar). Renders frappe-ui's desktop or mobile
  header; both move into the shell's header area.
-->
<template>
	<FPageHeaderMobile v-if="viewport.phone">
		<template #prefix>
			<Button v-if="back" variant="ghost" :route="back" :aria-label="t(close ? 'common.close' : 'common.back')">
				<template #icon><Icon :name="close ? 'x' : 'arrowLeft'" :size="18" /></template>
			</Button>
		</template>
		<PageHeaderMobileTitle :title="countText ? `${title} (${countText})` : title" />
		<template #suffix>
			<div class="flex items-center gap-1">
				<slot />
				<NotificationBell v-if="bell" />
			</div>
		</template>
	</FPageHeaderMobile>
	<FPageHeader v-else>
		<div class="flex min-w-0 items-center gap-2">
			<template v-if="back">
				<Button v-if="!crumb" variant="ghost" :route="back" :aria-label="t(close ? 'common.close' : 'common.back')">
					<template #icon><Icon :name="close ? 'x' : 'arrowLeft'" :size="16" /></template>
				</Button>
				<template v-else>
					<RouterLink :to="back" class="text-lg text-ink-gray-5 hover:text-ink-gray-7">{{ crumb }}</RouterLink>
					<Icon name="chevronRight" :size="14" class="text-ink-gray-4" />
				</template>
			</template>
			<PageHeaderTitle :title="title" />
			<Badge v-if="countText" theme="gray" :label="countText" />
		</div>
		<div class="flex items-center gap-2">
			<slot />
		</div>
	</FPageHeader>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { RouterLink } from 'vue-router';
import { Badge, Button, PageHeader as FPageHeader, PageHeaderMobile as FPageHeaderMobile, PageHeaderMobileTitle, PageHeaderTitle } from 'frappe-ui';
import Icon from '#lib/components/Icon.vue';
import { t } from '#lib/i18n/index.js';
import { viewport } from '#lib/viewport.js';
import NotificationBell from './NotificationBell.vue';

const props = withDefaults(
	defineProps<{
		title: string;
		back?: string;
		/** Parent page name: laptop shows "crumb > title", phone keeps the back arrow. */
		crumb?: string;
		count?: number | string;
		bell?: boolean;
		/** The back link closes a flow: X instead of an arrow. */
		close?: boolean;
	}>(),
	{ bell: true }
);
const countText = computed(() => (props.count === undefined || props.count === '' ? '' : String(props.count)));
</script>
