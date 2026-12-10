package id.haily.app

import android.content.Context

/**
 * The business server this phone is connected to and the sign-in token.
 * shortcut: kept in app-private SharedPreferences (not readable by other apps);
 * move to the Android Keystore if a device-theft threat model is needed.
 */
data class Session(val server: String, val token: String?) {
    companion object {
        private const val PREFS = "haily"

        fun load(context: Context): Session? {
            val p = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            val server = p.getString("server", null) ?: return null
            return Session(server, p.getString("token", null))
        }

        fun save(context: Context, server: String?, token: String?) {
            context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
                .putString("server", server)
                .putString("token", token)
                .apply()
        }
    }
}
