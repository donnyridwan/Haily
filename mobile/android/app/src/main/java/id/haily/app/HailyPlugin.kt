package id.haily.app

import android.Manifest
import android.location.Location
import android.location.LocationListener
import android.location.LocationManager
import android.os.Build
import android.os.CancellationSignal
import android.os.Handler
import android.os.Looper
import androidx.core.content.pm.PackageInfoCompat
import com.getcapacitor.JSObject
import com.getcapacitor.PermissionState
import com.getcapacitor.Plugin
import com.getcapacitor.PluginCall
import com.getcapacitor.PluginMethod
import com.getcapacitor.annotation.CapacitorPlugin
import com.getcapacitor.annotation.Permission
import com.getcapacitor.annotation.PermissionCallback

/**
 * Native helpers for the web app: the connected server + token, the APK build
 * number (for `min_apk_version`), and the current position with a mock-location flag.
 */
@CapacitorPlugin(
    name = "Haily",
    permissions = [
        Permission(
            alias = "location",
            strings = [Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION],
        ),
    ],
)
class HailyPlugin : Plugin() {

    @PluginMethod
    fun getSession(call: PluginCall) {
        val s = Session.load(context)
        val info = context.packageManager.getPackageInfo(context.packageName, 0)
        val out = JSObject()
        out.put("server", s?.server)
        out.put("token", s?.token)
        out.put("versionCode", PackageInfoCompat.getLongVersionCode(info))
        out.put("versionName", info.versionName)
        call.resolve(out)
    }

    @PluginMethod
    fun setSession(call: PluginCall) {
        Session.save(context, call.getString("server"), call.getString("token"))
        call.resolve()
    }

    @PluginMethod
    fun getPosition(call: PluginCall) {
        if (getPermissionState("location") != PermissionState.GRANTED) {
            requestPermissionForAlias("location", call, "onLocationPermission")
        } else {
            fetchPosition(call)
        }
    }

    @PermissionCallback
    private fun onLocationPermission(call: PluginCall) {
        if (getPermissionState("location") == PermissionState.GRANTED) fetchPosition(call)
        else call.reject("location_denied", "location_denied")
    }

    @Suppress("MissingPermission", "DEPRECATION")
    private fun fetchPosition(call: PluginCall) {
        val lm = context.getSystemService(LocationManager::class.java)
        val provider = when {
            lm.isProviderEnabled(LocationManager.GPS_PROVIDER) -> LocationManager.GPS_PROVIDER
            lm.isProviderEnabled(LocationManager.NETWORK_PROVIDER) -> LocationManager.NETWORK_PROVIDER
            else -> return call.reject("location_unavailable", "location_unavailable")
        }
        val main = Handler(Looper.getMainLooper())
        var done = false
        val deliver = { loc: Location? ->
            if (!done) {
                done = true
                if (loc == null) call.reject("location_unavailable", "location_unavailable")
                else {
                    val out = JSObject()
                    out.put("lat", loc.latitude)
                    out.put("lng", loc.longitude)
                    out.put("accuracy", loc.accuracy.toDouble())
                    out.put("mock", isMock(loc))
                    call.resolve(out)
                }
            }
        }
        val timeout = (call.getInt("timeout") ?: 20_000).toLong()
        main.postDelayed({ deliver(null) }, timeout)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            lm.getCurrentLocation(provider, CancellationSignal(), context.mainExecutor) { deliver(it) }
        } else {
            val listener = object : LocationListener {
                override fun onLocationChanged(location: Location) = deliver(location)
                override fun onProviderEnabled(provider: String) {}
                override fun onProviderDisabled(provider: String) {}
                @Deprecated("Required on Android 9 and older")
                override fun onStatusChanged(provider: String?, status: Int, extras: android.os.Bundle?) {}
            }
            lm.requestSingleUpdate(provider, listener, Looper.getMainLooper())
        }
    }

    @Suppress("DEPRECATION")
    private fun isMock(loc: Location): Boolean =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) loc.isMock else loc.isFromMockProvider
}
