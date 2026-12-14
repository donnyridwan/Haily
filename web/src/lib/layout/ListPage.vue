<!--
  List view in the Frappe CRM style: a toolbar (tabs/search on the left, filters on
  the right), the list edge to edge without a card around it, and a count footer.
  Put the page's PageHeader before it. Slots: #toolbar, #filters, default (the list), #footer.
-->
<template>
	<!-- Fills the screen under the page header (48px laptop; 52px + tab bar on phone) so the footer sits at the bottom. -->
	<div class="flex min-h-[calc(100dvh-49px)] flex-col max-md:min-h-[calc(100dvh-52px-64px)]">
		<div v-if="$slots.toolbar || $slots.filters" class="sticky top-0 z-10 flex flex-wrap items-center gap-2 border-b border-outline-gray-1 bg-surface-base px-4 py-2.5 md:px-5">
			<div class="flex min-w-0 flex-wrap items-center gap-2"><slot name="toolbar" /></div>
			<div class="flex flex-1 flex-wrap items-center justify-end gap-2"><slot name="filters" /></div>
		</div>
		<div class="flex-1"><slot /></div>
		<div v-if="$slots.footer" class="sticky bottom-0 border-t border-outline-gray-1 bg-surface-base px-4 py-2 text-sm text-ink-gray-5 md:px-5"><slot name="footer" /></div>
	</div>
</template>
