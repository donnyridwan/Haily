<template>
<!--
  Copy of frappe-ui's ToastProvider (swapped in by vite.config.ts) with translated
  screen-reader labels; frappe-ui's own says "Close toast" and "Notifications".
-->
  <!-- `--toast-offset-bottom` lifts the stack above app chrome at the bottom,
       such as a tab bar. MobileShell sets it to its nav height. -->
  <Toaster
    position="bottom-right"
    :container-aria-label="t('notif.title')"
    :offset="{ bottom: 'calc(24px + var(--toast-offset-bottom, 0px))' }"
    :mobile-offset="{ bottom: 'calc(16px + var(--toast-offset-bottom, 0px))' }"
    :close-button="true"
    :expand="false"
    :rich-colors="false"
    :visible-toasts="3"
    :toast-options="{
      unstyled: true,
      closeButtonAriaLabel: t('common.close'),
      classes: {
        toast:
          'group py-2.5 flex items-center px-4 bg-surface-gray-9 rounded-5 shadow-xl w-[360px] after:bg-transparent',
        title: 'text-p-base font-medium text-ink-base',
        description: 'text-p-base text-ink-base',
        icon: 'me-2 text-ink-base [&_svg]:size-4',
        closeButton:
          'order-1 ms-auto group-has-[[data-action]]:ms-0 grid place-items-center rounded-1 text-ink-base hover:bg-surface-gray-8 size-5 !transition-colors [&_svg]:size-4',
        actionButton:
          'flex shrink-0 items-center justify-center text-ink-blue-link font-medium py-1.5 px-2 h-7 text-base me-2 ms-auto bg-transparent hover:bg-surface-gray-8 rounded-4 !transition-colors',
        cancelButton:
          'flex text-ink-blue-link font-medium py-1.5 px-2 text-base hover:bg-surface-gray-8 transition-colors',
        error: '[&_[data-icon]]:text-ink-red-4',
        warning: '[&_[data-icon]]:text-ink-amber-4',
      },
    }"
  />
</template>

<script setup lang="ts">
import { onMounted } from 'vue';
import { Toaster } from 'vue-sonner';
// Same module instance as frappe-ui's `toast()` (not in the package's public exports).
import { showEarlyToasts } from '../../../node_modules/frappe-ui/src/components/Toast/toast';
import { t } from '#lib/i18n/index.js';

onMounted(showEarlyToasts);
</script>
