/**
 * A ticking clock that follows the server, not the phone: synced from
 * `server_time` in an API answer and advanced locally with the measured offset.
 */
import { clockOffset, serverNow } from './clock.js';

/** Use as `reactive(new ServerClock())`. */

export class ServerClock {
	offset: number | null = null;
	now = new Date();
	timer: ReturnType<typeof setInterval> | null = null;

	/** Record the server time from an answer that was requested at `sentAt`. */
	sync(serverIso: string, sentAt: number, receivedAt: number = Date.now()) {
		this.offset = clockOffset(serverIso, sentAt, receivedAt);
		this.now = serverNow(this.offset);
	}

	get synced() {
		return this.offset !== null;
	}

	start() {
		this.stop();
		this.timer = setInterval(() => {
			if (this.offset !== null) this.now = serverNow(this.offset);
		}, 1000);
		return () => this.stop();
	}

	stop() {
		if (this.timer) clearInterval(this.timer);
		this.timer = null;
	}
}
