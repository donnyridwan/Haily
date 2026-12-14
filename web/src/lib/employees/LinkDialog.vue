<!-- Invite link (03.4) or password reset link (03.11): copy, share via WhatsApp, and when it expires. -->
<template>
	<Modal v-model:open="open" size="xl" :title="invite ? t('employees.link.invite_title', { name }) : t('employees.link.reset_title')" :description="link ? t(invite ? 'employees.link.invite_text' : 'employees.link.reset_text', { name: first }) : undefined">
		<div v-if="link" class="flex flex-col gap-3">
			<div class="flex items-center gap-2 rounded border border-outline-gray-2 bg-surface-gray-1 py-1.5 pl-3 pr-1.5">
				<Icon :name="invite ? 'link' : 'key'" class="text-ink-gray-5" />
				<span id="invite-url" class="min-w-0 flex-1 select-all break-all font-mono text-sm text-ink-gray-8" :aria-label="t('employees.link.url')">{{ url.replace(/^https?:\/\//, '') }}</span>
				<Button :label="copied ? t('common.copied') : t('common.copy')" @click="copy">
					<template #prefix><Icon :name="copied ? 'check' : 'copy'" :size="14" /></template>
				</Button>
			</div>
			<Button size="md" :href="waShareUrl(message)" class="w-full">
				<template #prefix><Icon name="message" /></template>
				{{ t('employees.link.whatsapp') }}
			</Button>
			<Alert theme="blue" :description="invite ? t('employees.link.invite_note', { date: formatDate(tsDate(link.expires_at), { weekday: true }), name: first }) : t('employees.link.reset_note', { name: first })" />
		</div>
		<template #actions="{ close }">
			<div class="flex justify-end"><Button variant="solid" :label="t('common.done')" @click="close" /></div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { Alert, Button } from 'frappe-ui';
import { Icon, Modal } from '#lib/components/index.js';
import { formatDate } from '#lib/format.js';
import { t } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import { fullUrl, tsDate } from './labels.js';
import { firstName, waShareUrl } from './logic.js';
import type { LinkCreated } from './types.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ link: LinkCreated | null; name: string }>();

const copied = ref(false);
const url = computed(() => (props.link ? fullUrl(props.link.path) : ''));
const first = computed(() => firstName(props.name));
const invite = computed(() => props.link?.kind === 'invite');
const message = computed(() => t(invite.value ? 'employees.link.wa_invite' : 'employees.link.wa_reset', { name: first.value, business: session.info?.business.name ?? '', url: url.value }));

async function copy() {
	try {
		await navigator.clipboard.writeText(url.value);
	} catch {
		// Clipboard blocked (http, old browser): select the text so it can be copied by hand.
		const el = document.getElementById('invite-url');
		if (el) getSelection()?.selectAllChildren(el);
		return;
	}
	copied.value = true;
	setTimeout(() => (copied.value = false), 2000);
}
</script>
