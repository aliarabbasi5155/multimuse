package com.multimuse.app

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.Outline
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.util.Base64
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.ViewOutlineProvider
import android.view.WindowInsets
import android.webkit.PermissionRequest
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.webkit.ProfileStore
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

/**
 * MultiMuse for Android: several Muse accounts in one app. Each account is muse.ai in its own WebView with its
 * own WebView profile (cookies, storage), so every account stays signed in on its own. All accounts stay alive;
 * the rail at the bottom switches, and "stacked" shows two at once. Replies in accounts you are not looking at
 * bring a badge and a notification; each account's picture follows its own Muse avatar, live.
 */
private const val BAR = 44 // dp: the bar above each pane

class MainActivity : Activity() {
    data class Account(val id: String, var name: String, var color: String, val profile: String)

    private val palette = listOf("#8B7CFF", "#FF7A7A", "#2EC4B6", "#FFBA49", "#4F8CFF", "#F06292", "#3DDC97", "#A77BFF")
    private val accounts = mutableListOf<Account>()
    private val views = mutableMapOf<String, WebView>()
    private val avatars = mutableMapOf<String, Bitmap>()
    private val unread = mutableMapOf<String, Int>()
    private val needsLogin = mutableMapOf<String, Boolean>()
    private var current: String? = null
    private var second: String? = null
    private var stacked = false
    private var foreground = false

    private lateinit var stage: FrameLayout
    private lateinit var rail: LinearLayout
    private lateinit var tools: LinearLayout
    private lateinit var empty: LinearLayout
    private val bars = mutableListOf<PaneBar>()

    /** The bar above one pane: the account's face and name, then back, forward, reload and the ⋯ menu. */
    private inner class PaneBar {
        var id: String? = null
        val face = FrameLayout(this@MainActivity)
        val name = TextView(this@MainActivity).apply {
            setTextColor(Color.parseColor("#F4F4F5")); textSize = 14f; setTypeface(typeface, Typeface.BOLD)
            setPadding(dp(9), 0, dp(6), 0); maxLines = 1; ellipsize = android.text.TextUtils.TruncateAt.END
        }
        val chip = TextView(this@MainActivity).apply {
            text = "Not signed in"; textSize = 10.5f; setTextColor(Color.parseColor("#FFBA49")); setPadding(dp(7), dp(1), dp(7), dp(2))
            background = GradientDrawable().apply { setColor(Color.parseColor("#26FFBA49")); cornerRadius = dp(9).toFloat() }
        }
        val back = iconButton(R.drawable.ic_back, "Back") { id?.let { views[it]?.takeIf { v -> v.canGoBack() }?.goBack() } }
        val forward = iconButton(R.drawable.ic_forward, "Forward") { id?.let { views[it]?.takeIf { v -> v.canGoForward() }?.goForward() } }
        val reload = iconButton(R.drawable.ic_reload, "Reload") { id?.let { views[it]?.reload() } }
        val more = iconButton(R.drawable.ic_more, "More") { v -> id?.let { paneMenu(it, v) } }
        val line = View(this@MainActivity)
        val view = FrameLayout(this@MainActivity).apply {
            setBackgroundColor(Color.parseColor("#121214"))
            val row = LinearLayout(context).apply { gravity = Gravity.CENTER_VERTICAL; setPadding(dp(12), 0, dp(4), 0) }
            row.addView(face, LinearLayout.LayoutParams(dp(24), dp(24)))
            row.addView(name, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { weight = 0f })
            row.addView(chip)
            row.addView(View(context), LinearLayout.LayoutParams(0, 1, 1f))
            listOf(back, forward, reload, more).forEach { row.addView(it) }
            addView(row, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
            addView(line, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1), Gravity.BOTTOM))
            setOnClickListener { this@PaneBar.id?.let { if (it != current) select(it) } }
        }

        fun bind(account: Account, focused: Boolean) {
            if (id != account.id || face.childCount == 0) {
                face.removeAllViews()
                face.addView(faceView(account, dp(24)), FrameLayout.LayoutParams(dp(24), dp(24)))
            }
            id = account.id
            name.text = account.name
            chip.visibility = if (needsLogin[account.id] == true) View.VISIBLE else View.GONE
            line.setBackgroundColor(Color.parseColor(if (focused) "#8B7CFF" else "#27272A"))
            nav()
        }

        /** Back and forward are dimmed when there is nowhere to go. */
        fun nav() {
            val v = id?.let { views[it] }
            back.isEnabled = v?.canGoBack() == true; back.alpha = if (back.isEnabled) 1f else 0.35f
            forward.isEnabled = v?.canGoForward() == true; forward.alpha = if (forward.isEnabled) 1f else 0.35f
        }
    }
    private val bridge by lazy { assets.open("bridge.js").bufferedReader().readText() }
    private var pendingPermission: PermissionRequest? = null
    private var pendingFiles: ValueCallback<Array<Uri>>? = null

    private val prefs by lazy { getSharedPreferences("multimuse", MODE_PRIVATE) }
    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        load()
        buildUi()
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)) {
            AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert).setTitle("Update Android System WebView")
                .setMessage("MultiMuse needs a recent Android System WebView to keep accounts apart. Update it in the Play Store, then open MultiMuse again.")
                .setPositiveButton("OK", null).show()
        }
        accounts.forEach { openView(it) }
        if (Build.VERSION.SDK_INT >= 33 && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
        }
        getSystemService(NotificationManager::class.java)
            .createNotificationChannel(NotificationChannel("replies", "Muse replies", NotificationManager.IMPORTANCE_DEFAULT))
        intent?.getStringExtra("account")?.let { current = it }
        render()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        intent.getStringExtra("account")?.let { select(it) }
    }

    override fun onResume() { super.onResume(); foreground = true; clearVisible(); render() }
    override fun onPause() { super.onPause(); foreground = false; save() }

    @Deprecated("Back goes back in the Muse page first")
    override fun onBackPressed() {
        val v = current?.let { views[it] }
        if (v != null && v.canGoBack()) v.goBack() else @Suppress("DEPRECATION") super.onBackPressed()
    }

    // ---------- storage ----------

    private fun load() {
        val arr = JSONArray(prefs.getString("accounts", "[]"))
        for (i in 0 until arr.length()) {
            val o = arr.getJSONObject(i)
            accounts += Account(o.getString("id"), o.getString("name"), o.optString("color", palette[i % palette.size]), o.getString("profile"))
            prefs.getString("avatar-${o.getString("id")}", null)?.let { decode(it)?.let { b -> avatars[o.getString("id")] = b } }
        }
        current = prefs.getString("current", accounts.firstOrNull()?.id)
        second = prefs.getString("second", null)
        stacked = prefs.getBoolean("stacked", false)
    }

    private fun save() {
        val arr = JSONArray()
        accounts.forEach { arr.put(JSONObject().put("id", it.id).put("name", it.name).put("color", it.color).put("profile", it.profile)) }
        prefs.edit().putString("accounts", arr.toString()).putString("current", current).putString("second", second)
            .putBoolean("stacked", stacked).apply()
    }

    private fun decode(dataUrl: String): Bitmap? = try {
        val bytes = Base64.decode(dataUrl.substringAfter(","), Base64.DEFAULT)
        BitmapFactory.decodeByteArray(bytes, 0, bytes.size)
    } catch (e: Exception) { null }

    // ---------- the accounts' web views ----------

    @SuppressLint("SetJavaScriptEnabled")
    private fun openView(a: Account) {
        val v = WebView(this)
        if (WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)) {
            ProfileStore.getInstance().getOrCreateProfile(a.profile)
            WebViewCompat.setProfile(v, a.profile) // must come before anything else touches the view
        }
        v.setBackgroundColor(Color.parseColor("#121214"))
        v.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            mediaPlaybackRequiresUserGesture = false
            setSupportMultipleWindows(false)
            // Meta's sign-in turns away pages that say they are an embedded web view.
            userAgentString = userAgentString.replace("; wv", "")
        }
        val origins = setOf("https://muse.ai", "https://*.muse.ai")
        if (WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER)) {
            WebViewCompat.addWebMessageListener(v, "MultiMuse", origins) { _, message, _, _, _ ->
                message.data?.let { onBridge(a.id, it) }
            }
        }
        if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
            WebViewCompat.addDocumentStartJavaScript(v, bridge, origins)
        }
        v.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, req: WebResourceRequest): Boolean {
                val host = req.url.host ?: return false
                val meta = listOf("muse.ai", "meta.com", "facebook.com", "fbcdn.net", "instagram.com", "whatsapp.com")
                if (meta.any { host == it || host.endsWith(".$it") }) return false
                startActivity(Intent(Intent.ACTION_VIEW, req.url)) // other sites: the phone's browser
                return true
            }
            override fun doUpdateVisitedHistory(view: WebView, url: String?, isReload: Boolean) {
                bars.filter { it.id == a.id }.forEach { it.nav() }
            }
            override fun onPageFinished(view: WebView, url: String?) {
                if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) view.evaluateJavascript(bridge, null)
            }
        }
        v.webChromeClient = object : WebChromeClient() {
            // Voice calls: the page asks for the microphone; the app asks Android once, then grants it.
            override fun onPermissionRequest(request: PermissionRequest) {
                runOnUiThread {
                    val needs = mutableListOf<String>()
                    if (request.resources.contains(PermissionRequest.RESOURCE_AUDIO_CAPTURE)) needs += Manifest.permission.RECORD_AUDIO
                    if (request.resources.contains(PermissionRequest.RESOURCE_VIDEO_CAPTURE)) needs += Manifest.permission.CAMERA
                    val missing = needs.filter { checkSelfPermission(it) != PackageManager.PERMISSION_GRANTED }
                    if (missing.isEmpty()) request.grant(request.resources)
                    else { pendingPermission = request; requestPermissions(missing.toTypedArray(), 2) }
                }
            }
            override fun onShowFileChooser(view: WebView, callback: ValueCallback<Array<Uri>>, params: FileChooserParams): Boolean {
                pendingFiles?.onReceiveValue(null)
                pendingFiles = callback
                return try { startActivityForResult(params.createIntent(), 3); true } catch (e: Exception) { pendingFiles = null; false }
            }
        }
        v.loadUrl("https://muse.ai/")
        views[a.id] = v
        stage.addView(v, FrameLayout.LayoutParams(0, 0))
    }

    override fun onRequestPermissionsResult(code: Int, perms: Array<out String>, results: IntArray) {
        if (code == 2) {
            val req = pendingPermission ?: return
            pendingPermission = null
            if (results.isNotEmpty() && results.all { it == PackageManager.PERMISSION_GRANTED }) req.grant(req.resources) else req.deny()
        }
    }

    @Deprecated("File picker result for Muse uploads")
    override fun onActivityResult(code: Int, result: Int, data: Intent?) {
        if (code == 3) {
            pendingFiles?.onReceiveValue(WebChromeClient.FileChooserParams.parseResult(result, data))
            pendingFiles = null
        }
    }

    private fun onBridge(id: String, json: String) {
        val o = try { JSONObject(json) } catch (e: Exception) { return }
        when (o.optString("kind")) {
            "status" -> { needsLogin[id] = o.optBoolean("needsLogin"); checkCompat(id, o.optJSONObject("compat")); render() }
            "avatar" -> decode(o.optString("img"))?.let {
                if (!avatars.containsKey(id)) prefs.edit().putString("avatar-$id", o.optString("img")).apply()
                avatars[id] = it
                updateFaces(id)
            }
            "reply" -> onReply(id, o.optString("text"))
            "focus" -> if (stacked && id != current && id == second) { second = current; current = id; render() }
        }
    }

    private val compatWarned = mutableSetOf<String>()

    /** Muse changed its site so that something MultiMuse relies on is gone (bridge.js): say so once per run. */
    private fun checkCompat(id: String, c: JSONObject?) {
        c ?: return
        val problem = when {
            c.optString("replies") == "broken" -> "replies"
            c.optString("state") == "unknown" -> "state"
            else -> return
        }
        if (!compatWarned.add("$id:$problem")) return
        if (Build.VERSION.SDK_INT >= 33 && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) return
        val name = accounts.find { it.id == id }?.name ?: return
        val text = if (problem == "replies") "Muse changed its site: MultiMuse can't spot new replies in $name for now. An update of MultiMuse fixes this."
            else "Muse changed its site: MultiMuse can't tell whether $name is signed in. An update of MultiMuse fixes this."
        val n = android.app.Notification.Builder(this, "replies").setSmallIcon(android.R.drawable.stat_notify_error)
            .setContentTitle("MultiMuse needs an update").setContentText(text)
            .setStyle(android.app.Notification.BigTextStyle().bigText(text)).setAutoCancel(true).build()
        getSystemService(NotificationManager::class.java).notify("compat:$id:$problem".hashCode(), n)
    }

    private fun visibleIds() = listOfNotNull(current, if (stacked) second else null)

    private fun clearVisible() { visibleIds().forEach { unread.remove(it) } }

    private fun onReply(id: String, text: String) {
        if (foreground && id in visibleIds()) return
        unread[id] = (unread[id] ?: 0) + 1
        render()
        if (Build.VERSION.SDK_INT >= 33 && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) return
        val name = accounts.find { it.id == id }?.name ?: return
        val open = PendingIntent.getActivity(this, id.hashCode(), Intent(this, MainActivity::class.java).putExtra("account", id),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        val n = android.app.Notification.Builder(this, "replies").setSmallIcon(android.R.drawable.stat_notify_chat)
            .setContentTitle(name).setContentText(text.take(160).ifBlank { "New reply" }).setContentIntent(open).setAutoCancel(true)
            .setNumber(unread[id] ?: 1).build()
        getSystemService(NotificationManager::class.java).notify(id.hashCode(), n)
    }

    // ---------- the screen ----------

    private fun buildUi() {
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setBackgroundColor(Color.parseColor("#121214")) }
        root.setOnApplyWindowInsetsListener { view, insets ->
            val bars = if (Build.VERSION.SDK_INT >= 30) insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.ime())
            else null
            if (bars != null) view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            insets
        }
        stage = FrameLayout(this)
        empty = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; gravity = Gravity.CENTER; setPadding(dp(32), 0, dp(32), 0)
            addView(TextView(context).apply { text = "All your Muse accounts, one app"; textSize = 22f; setTextColor(Color.WHITE); gravity = Gravity.CENTER; setTypeface(typeface, Typeface.BOLD) })
            addView(TextView(context).apply {
                text = "Add each account once. MultiMuse keeps every one signed in on its own and running side by side.\n\nIndependent open-source app, not affiliated with Meta."
                textSize = 14f; setTextColor(Color.parseColor("#A1A1AA")); gravity = Gravity.CENTER; setPadding(0, dp(12), 0, dp(24))
            })
            addView(TextView(context).apply {
                text = "Add your first account"; textSize = 15f; setTextColor(Color.WHITE); setTypeface(typeface, Typeface.BOLD)
                setPadding(dp(24), dp(14), dp(24), dp(14))
                background = GradientDrawable().apply { setColor(Color.parseColor("#8B7CFF")); cornerRadius = dp(12).toFloat() }
                setOnClickListener { addDialog() }
            })
        }
        stage.addView(empty, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        repeat(2) { bars += PaneBar().also { b -> b.view.visibility = View.GONE; stage.addView(b.view, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(BAR))) } }
        root.addView(stage, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))

        // Rail: the accounts, then "+".
        rail = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; setPadding(dp(8), dp(6), dp(8), dp(6)) }
        // The accounts scroll; the layout and "+" buttons stay at the right edge.
        val scroll = HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(rail) }
        tools = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; setPadding(dp(2), 0, dp(8), 0) }
        val bottom = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; setBackgroundColor(Color.parseColor("#121214")) }
        bottom.addView(scroll, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        bottom.addView(View(this).apply { setBackgroundColor(Color.parseColor("#27272A")) }, LinearLayout.LayoutParams(dp(1), dp(36)))
        bottom.addView(tools)
        root.addView(View(this).apply { setBackgroundColor(Color.parseColor("#27272A")) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 1))
        root.addView(bottom, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        setContentView(root)
        stage.addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ -> place() }
    }

    /** A round, quiet icon button with the system's touch ripple. */
    private fun iconButton(icon: Int, label: String, size: Int = 40, action: (View) -> Unit) = ImageView(this).apply {
        setImageResource(icon); imageTintList = android.content.res.ColorStateList.valueOf(Color.parseColor("#A1A1AA"))
        val pad = dp((size - 22) / 2); setPadding(pad, pad, pad, pad); contentDescription = label
        val ripple = android.util.TypedValue()
        theme.resolveAttribute(android.R.attr.selectableItemBackgroundBorderless, ripple, true)
        setBackgroundResource(ripple.resourceId)
        layoutParams = LinearLayout.LayoutParams(dp(size), dp(size)); setOnClickListener { action(it) }
        if (Build.VERSION.SDK_INT >= 26) tooltipText = label
    }

    /** A round face: the account's live Muse avatar, or its initial on its colour. */
    private fun faceView(a: Account, size: Int): View {
        val box = FrameLayout(this).apply { tag = "face:${a.id}" }
        val img = avatars[a.id]
        val child: View = if (img != null) ImageView(this).apply { setImageBitmap(img); scaleType = ImageView.ScaleType.CENTER_CROP }
        else TextView(this).apply {
            text = a.name.take(1).uppercase(); gravity = Gravity.CENTER; setTextColor(Color.WHITE); textSize = size / 2.6f / resources.displayMetrics.scaledDensity * resources.displayMetrics.density
            setTypeface(typeface, Typeface.BOLD)
        }
        box.background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(Color.parseColor(a.color)) }
        box.outlineProvider = object : ViewOutlineProvider() { override fun getOutline(v: View, o: Outline) { o.setOval(0, 0, v.width, v.height) } }
        box.clipToOutline = true
        box.addView(child, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        return box
    }

    private fun updateFaces(id: String) {
        val img = avatars[id] ?: return
        (listOf<ViewGroup>(rail) + bars.map { it.face }).forEach { parent ->
            parent.findViewWithTag<FrameLayout>("face:$id")?.let { box ->
                val child = box.getChildAt(0)
                if (child is ImageView) child.setImageBitmap(img) else render()
            }
        }
    }

    private fun render() {
        rail.removeAllViews()
        accounts.forEachIndexed { i, a ->
            val item = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; gravity = Gravity.CENTER_HORIZONTAL; setPadding(dp(6), dp(4), dp(6), dp(2)) }
            val holder = FrameLayout(this)
            val on = a.id == current
            val ring = FrameLayout(this).apply {
                setPadding(dp(3), dp(3), dp(3), dp(3))
                background = GradientDrawable().apply {
                    shape = GradientDrawable.OVAL; setColor(Color.TRANSPARENT)
                    setStroke(dp(2), when { on -> Color.parseColor("#8B7CFF"); stacked && a.id == second -> Color.parseColor("#66FFFFFF"); else -> Color.TRANSPARENT })
                }
                addView(faceView(a, dp(40)), FrameLayout.LayoutParams(dp(40), dp(40)))
            }
            holder.addView(ring, FrameLayout.LayoutParams(dp(48), dp(48)))
            unread[a.id]?.takeIf { it > 0 }?.let { n ->
                holder.addView(TextView(this).apply {
                    text = if (n > 99) "99+" else "$n"; textSize = 10f; setTextColor(Color.WHITE); gravity = Gravity.CENTER; setPadding(dp(5), 0, dp(5), 0)
                    background = GradientDrawable().apply { setColor(Color.parseColor("#E5484D")); cornerRadius = dp(9).toFloat() }
                }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, dp(18), Gravity.END or Gravity.TOP))
            }
            if (needsLogin[a.id] == true) holder.addView(View(this).apply {
                background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(Color.parseColor("#FFBA49")); setStroke(dp(2), Color.parseColor("#121214")) }
            }, FrameLayout.LayoutParams(dp(13), dp(13), Gravity.END or Gravity.BOTTOM))
            item.addView(holder)
            item.addView(TextView(this).apply {
                text = a.name; textSize = 11f; maxLines = 1; setTextColor(Color.parseColor(if (on) "#F4F4F5" else "#A1A1AA"))
                maxWidth = dp(64); ellipsize = android.text.TextUtils.TruncateAt.END
            })
            item.setOnClickListener { select(a.id) }
            item.setOnLongClickListener { accountMenu(a, i); true }
            rail.addView(item)
        }
        tools.removeAllViews()
        if (accounts.size > 1) tools.addView(iconButton(if (stacked) R.drawable.ic_stacked else R.drawable.ic_single,
            if (stacked) "Show one account" else "Show two at once", 48) { toggleStacked() })
        tools.addView(iconButton(R.drawable.ic_plus, "Add account", 48) { addDialog() })

        val shown = visibleIds().mapNotNull { id -> accounts.find { it.id == id } }
        bars.forEachIndexed { i, b ->
            val acc = shown.getOrNull(i)
            if (acc == null) { b.view.visibility = View.GONE; b.id = null } else { b.bind(acc, stacked && acc.id == current); b.view.visibility = View.VISIBLE }
        }
        empty.visibility = if (accounts.isEmpty()) View.VISIBLE else View.GONE
        place()
    }

    /** Lays out the account on screen (or two, stacked); the others stay alive behind, invisible. */
    private fun place() {
        val h = stage.height
        if (h == 0) return
        val shown = visibleIds().filter { views.containsKey(it) }
        val paneH = if (shown.size == 2) h / 2 else h
        views.forEach { (id, v) ->
            val i = shown.indexOf(id)
            val lp = v.layoutParams as FrameLayout.LayoutParams
            if (i < 0) {
                v.visibility = View.INVISIBLE
            } else {
                lp.width = ViewGroup.LayoutParams.MATCH_PARENT
                lp.height = paneH - dp(BAR)
                lp.gravity = Gravity.TOP
                lp.topMargin = i * paneH + dp(BAR)
                v.layoutParams = lp
                v.visibility = View.VISIBLE
            }
        }
        bars.forEachIndexed { i, b ->
            val lp = b.view.layoutParams as FrameLayout.LayoutParams
            lp.topMargin = i * paneH
            b.view.layoutParams = lp
            b.view.bringToFront()
        }
    }

    /** The ⋯ menu of a pane: Muse home, one or two at once, and the account itself. */
    private fun paneMenu(id: String, anchor: View) {
        val a = accounts.find { it.id == id } ?: return
        val menu = android.widget.PopupMenu(this, anchor)
        menu.menu.add(0, 1, 0, "Muse home")
        if (accounts.size > 1) menu.menu.add(0, 2, 1, if (stacked) "Show only ${a.name}" else "Show two at once")
        if (stacked && accounts.size > 2) menu.menu.add(0, 3, 2, "Show another account here")
        menu.menu.add(1, 4, 3, "Rename")
        menu.menu.add(1, 5, 4, "Change colour")
        menu.menu.add(1, 6, 5, "Remove…")
        menu.menu.add(2, 7, 6, "MultiMuse ${packageManager.getPackageInfo(packageName, 0).versionName}").isEnabled = false
        menu.setOnMenuItemClickListener { item ->
            when (item.itemId) {
                1 -> views[id]?.loadUrl("https://muse.ai/")
                2 -> { current = id; toggleStacked() }
                3 -> swapDialog(id)
                4 -> addDialog(a)
                5 -> { a.color = palette[(palette.indexOf(a.color) + 1).mod(palette.size)]; save(); render() }
                6 -> confirmRemove(a)
            }
            true
        }
        menu.show()
    }

    /** Two at once: pick which account fills this pane. */
    private fun swapDialog(id: String) {
        val others = accounts.filter { it.id !in visibleIds() }
        AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert).setTitle("Show here")
            .setItems(others.map { it.name }.toTypedArray()) { _, which ->
                val pick = others[which].id
                if (id == current) current = pick else second = pick
                clearVisible(); save(); render()
            }.show()
    }

    private fun confirmRemove(a: Account) {
        AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert).setTitle("Remove ${a.name}?")
            .setMessage("Its sign-in and data are deleted from this phone.")
            .setPositiveButton("Remove") { _, _ -> remove(a) }.setNegativeButton("Cancel", null).show()
    }

    private fun select(id: String) {
        if (stacked && id == second) second = current
        current = id
        if (stacked && second == null) second = accounts.firstOrNull { it.id != id }?.id
        clearVisible()
        save()
        render()
    }

    private fun toggleStacked() {
        if (accounts.size < 2) return
        stacked = !stacked
        if (stacked && (second == null || second == current || accounts.none { it.id == second })) second = accounts.firstOrNull { it.id != current }?.id
        clearVisible()
        save()
        render()
    }

    private fun addDialog(edit: Account? = null) {
        val input = EditText(this).apply { hint = "Work, Personal, Research…"; setText(edit?.name ?: ""); setSingleLine() }
        val box = FrameLayout(this).apply { setPadding(dp(20), dp(8), dp(20), 0); addView(input) }
        AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert).setTitle(if (edit == null) "Add a Muse account" else "Rename account").setView(box)
            .setPositiveButton(if (edit == null) "Add" else "Save") { _, _ ->
                val name = input.text.toString().trim().ifEmpty { return@setPositiveButton }
                if (edit != null) { edit.name = name } else {
                    val a = Account(UUID.randomUUID().toString().take(8), name, palette[accounts.size % palette.size], UUID.randomUUID().toString())
                    accounts += a
                    openView(a)
                    current = a.id
                }
                save(); render()
            }.setNegativeButton("Cancel", null).show()
    }

    private fun accountMenu(a: Account, index: Int) {
        val colors = palette
        AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert).setTitle(a.name).setItems(arrayOf("Rename", "Change colour", "Reload", "Remove")) { _, which ->
            when (which) {
                0 -> addDialog(a)
                1 -> { a.color = colors[(colors.indexOf(a.color) + 1).mod(colors.size)]; save(); render() }
                2 -> views[a.id]?.reload()
                3 -> confirmRemove(a)
            }
        }.show()
        index.hashCode()
    }

    private fun remove(a: Account) {
        views.remove(a.id)?.let { stage.removeView(it); it.destroy() }
        accounts.remove(a)
        avatars.remove(a.id); unread.remove(a.id)
        prefs.edit().remove("avatar-${a.id}").apply()
        if (WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)) {
            stage.post { try { ProfileStore.getInstance().deleteProfile(a.profile) } catch (e: Exception) { } }
        }
        if (current == a.id) current = accounts.firstOrNull()?.id
        if (second == a.id) second = null
        if (accounts.size < 2) stacked = false
        save(); render()
    }
}
