/** Runs once before the app starts in the browser. */
export async function init() {
	// Dead code outside the demo build, so the dummy data never ships with the real app.
	if (__HAILY_DEMO__) (await import('#lib/demo/mock.js')).start();
}
