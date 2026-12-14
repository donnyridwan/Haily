/** Short-lived messages at the bottom of the screen. */
class Toasts {
	items = $state<{ id: number; text: string; tone: 'ok' | 'error' }[]>([]);
	#next = 1;
	show(text: string, tone: 'ok' | 'error' = 'ok') {
		const id = this.#next++;
		this.items.push({ id, text, tone });
		setTimeout(() => (this.items = this.items.filter((i) => i.id !== id)), 3500);
	}
}
export const toast = new Toasts();
