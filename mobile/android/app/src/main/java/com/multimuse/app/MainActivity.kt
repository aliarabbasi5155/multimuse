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
import android.content.res.ColorStateList
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.Outline
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.text.InputFilter
import android.text.TextUtils
import android.transition.ChangeBounds
import android.transition.Fade
import android.transition.TransitionManager
import android.transition.TransitionSet
import android.util.Base64
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.ViewOutlineProvider
import android.view.WindowInsets
import android.view.animation.PathInterpolator
import android.webkit.PermissionRequest
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.webkit.ProfileStore
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

private const val BAR = 48 // dp: the bar above each pane
private const val BG = "#121214"
private const val CARD = "#1C1C20"
private const val LINE = "#2A2A2F"
private const val TEXT = "#F4F4F5"
private const val MUTED = "#A1A1AA"
private const val ACCENT = "#8B7CFF"
private const val AMBER = "#FFBA49"
private const val RED = "#E5484D"

/** Material's standard easing: quick start, soft landing. */
private val EASE = PathInterpolator(0.2f, 0f, 0f, 1f)

/**
 * MultiMuse for Android: several Muse accounts in one app. Each account is muse.ai in its own WebView with its
 * own WebView profile (cookies, storage), so every account stays signed in on its own. All accounts stay alive.
 * The bar at the top of each pane shows its account: tap the name to switch or add accounts; the split button shows
 * two at once. Replies in accounts you are not looking at bring a badge and a notification.
 */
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
    /** Two at once: the pane you last touched (its bar gets the violet line; Back acts there). The order never changes. */
    private var focus: String? = null
    private var stacked = false
    private var foreground = false

    private lateinit var root: FrameLayout
    private lateinit var stage: FrameLayout
    private lateinit var empty: LinearLayout
    private val bars = mutableListOf<PaneBar>()
    private var popover: View? = null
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
        if (popover != null) { closePopover(); return }
        val v = (focus?.takeIf { stacked && it in visibleIds() } ?: current)?.let { views[it] }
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
                prefs.edit().putString("avatar-$id", o.optString("img")).apply() // rare: see bridge.js
                avatars[id] = it
                updateFaces(id)
            }
            "reply" -> onReply(id, o.optString("text"))
            // Touching a pane only moves the focus line there: swapping the panes mid-swipe moved the wrong one.
            "focus" -> if (stacked && id != focus && id in visibleIds()) { focus = id; bars.forEach { b -> b.id?.let { b.line.setBackgroundColor(color(if (it == focus) ACCENT else LINE)) } } }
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

    private fun color(hex: String) = Color.parseColor(hex)

    private fun rounded(fill: String, radius: Int, stroke: String? = null) = GradientDrawable().apply {
        setColor(color(fill)); cornerRadius = dp(radius).toFloat()
        if (stroke != null) setStroke(dp(1), color(stroke))
    }

    private fun ripple(view: View, borderless: Boolean) {
        val v = TypedValue()
        theme.resolveAttribute(if (borderless) android.R.attr.selectableItemBackgroundBorderless else android.R.attr.selectableItemBackground, v, true)
        if (borderless) view.setBackgroundResource(v.resourceId) else view.foreground = getDrawable(v.resourceId)
    }

    private fun buildUi() {
        root = FrameLayout(this).apply { setBackgroundColor(color(BG)) }
        root.setOnApplyWindowInsetsListener { view, insets ->
            if (Build.VERSION.SDK_INT >= 30) {
                val b = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.ime())
                view.setPadding(b.left, b.top, b.right, b.bottom)
            }
            insets
        }
        stage = FrameLayout(this)
        empty = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; gravity = Gravity.CENTER; setPadding(dp(32), 0, dp(32), 0)
            addView(TextView(context).apply { text = "All your Muse accounts, one app"; textSize = 22f; setTextColor(Color.WHITE); gravity = Gravity.CENTER; setTypeface(typeface, Typeface.BOLD) })
            addView(TextView(context).apply {
                text = "Add each account once. MultiMuse keeps every one signed in on its own and running side by side.\n\nIndependent open-source app, not affiliated with Meta."
                textSize = 14f; setTextColor(color(MUTED)); gravity = Gravity.CENTER; setPadding(0, dp(12), 0, dp(24))
            })
            addView(TextView(context).apply {
                text = "Add your first account"; textSize = 15f; setTextColor(Color.WHITE); setTypeface(typeface, Typeface.BOLD)
                setPadding(dp(24), dp(14), dp(24), dp(14)); background = rounded(ACCENT, 12)
                setOnClickListener { addDialog() }
            })
        }
        stage.addView(empty, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        repeat(2) { i ->
            bars += PaneBar(i).also { b -> b.view.visibility = View.GONE; stage.addView(b.view, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(BAR))) }
        }
        root.addView(stage, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        setContentView(root)
        stage.addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom -> if (bottom - top != oldBottom - oldTop) place(false) }
    }

    /** A round, quiet icon button with the system's touch ripple. */
    private fun iconButton(icon: Int, label: String, size: Int = 40, action: (View) -> Unit) = ImageView(this).apply {
        setImageResource(icon); imageTintList = ColorStateList.valueOf(color(MUTED))
        val pad = dp((size - 22) / 2); setPadding(pad, pad, pad, pad); contentDescription = label
        ripple(this, true)
        layoutParams = LinearLayout.LayoutParams(dp(size), dp(size)); setOnClickListener { action(it) }
        if (Build.VERSION.SDK_INT >= 26) tooltipText = label
    }

    /** A round face: the account's Muse avatar, or its initial on its colour (sized to the circle). */
    private fun faceView(a: Account, size: Int): View {
        val box = FrameLayout(this).apply { tag = "face:${a.id}" }
        val img = avatars[a.id]
        val child: View = if (img != null) ImageView(this).apply { setImageBitmap(img); scaleType = ImageView.ScaleType.CENTER_CROP }
        else TextView(this).apply {
            text = a.name.trim().take(1).uppercase().ifEmpty { "?" }; gravity = Gravity.CENTER; setTextColor(Color.WHITE)
            setTextSize(TypedValue.COMPLEX_UNIT_PX, size * 0.44f); includeFontPadding = false; setTypeface(typeface, Typeface.BOLD)
        }
        box.background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(color(a.color)) }
        box.outlineProvider = object : ViewOutlineProvider() { override fun getOutline(v: View, o: Outline) { o.setOval(0, 0, v.width, v.height) } }
        box.clipToOutline = true
        box.addView(child, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        return box
    }

    private fun updateFaces(id: String) {
        val img = avatars[id] ?: return
        bars.forEach { b ->
            b.face.findViewWithTag<FrameLayout>("face:$id")?.let { box ->
                val child = box.getChildAt(0)
                if (child is ImageView) child.setImageBitmap(img) else b.bindFace(true)
            }
        }
    }

    /** The bar above one pane: its account (tap: switch or add), the split button, back, forward, reload, ⋯. */
    private inner class PaneBar(val index: Int) {
        var id: String? = null
        val face = FrameLayout(this@MainActivity)
        val name = TextView(this@MainActivity).apply {
            setTextColor(color(TEXT)); textSize = 15f; setTypeface(typeface, Typeface.BOLD)
            maxLines = 1; ellipsize = TextUtils.TruncateAt.END; setPadding(dp(9), 0, dp(2), 0)
        }
        val chevron = ImageView(this@MainActivity).apply { setImageResource(R.drawable.ic_chevron_down); imageTintList = ColorStateList.valueOf(color(MUTED)) }
        val badge = TextView(this@MainActivity).apply {
            textSize = 10.5f; setTextColor(Color.WHITE); gravity = Gravity.CENTER; setPadding(dp(6), 0, dp(6), 0)
            background = rounded(RED, 9); minWidth = dp(18); setTypeface(typeface, Typeface.BOLD)
        }
        val chip = View(this@MainActivity).apply {
            background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(color(AMBER)) }
            contentDescription = "Not signed in"
        }
        val switcher = LinearLayout(this@MainActivity).apply {
            gravity = Gravity.CENTER_VERTICAL; setPadding(dp(6), dp(4), dp(8), dp(4))
            addView(face, LinearLayout.LayoutParams(dp(28), dp(28)))
            addView(name, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { width = ViewGroup.LayoutParams.WRAP_CONTENT; weight = 0f })
            addView(chip, LinearLayout.LayoutParams(dp(8), dp(8)).apply { marginStart = dp(6) })
            addView(chevron, LinearLayout.LayoutParams(dp(16), dp(16)).apply { marginStart = dp(4) })
            addView(badge, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, dp(18)).apply { marginStart = dp(6) })
            background = rounded(BG, 18); ripple(this, false)
            setOnClickListener { id?.let { accountPicker(index, this) } }
            contentDescription = "Switch account"
        }
        val split = iconButton(R.drawable.ic_single, "Show two at once") { toggleStacked() }
        val back = iconButton(R.drawable.ic_back, "Back") { id?.let { views[it]?.takeIf { v -> v.canGoBack() }?.goBack() } }
        val forward = iconButton(R.drawable.ic_forward, "Forward") { id?.let { views[it]?.takeIf { v -> v.canGoForward() }?.goForward() } }
        val reload = iconButton(R.drawable.ic_reload, "Reload") { id?.let { views[it]?.reload() } }
        val more = iconButton(R.drawable.ic_more, "More") { v -> id?.let { paneMenu(it, v) } }
        val line = View(this@MainActivity)
        val view = FrameLayout(this@MainActivity).apply {
            setBackgroundColor(color(BG))
            val row = LinearLayout(context).apply { gravity = Gravity.CENTER_VERTICAL; setPadding(dp(6), 0, dp(2), 0) }
            // The account takes what the buttons leave; a long name is cut with "…".
            row.addView(FrameLayout(context).apply { addView(switcher, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER_VERTICAL)) },
                LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f))
            listOf(split, back, forward, reload, more).forEach { row.addView(it) }
            addView(row, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
            addView(line, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1), Gravity.BOTTOM))
        }
        private var faceOf: String? = null

        fun bindFace(force: Boolean = false) {
            val a = accounts.find { it.id == id } ?: return
            if (!force && faceOf == a.id + a.color + a.name.take(1) + avatars.containsKey(a.id)) return
            faceOf = a.id + a.color + a.name.take(1) + avatars.containsKey(a.id)
            face.removeAllViews()
            face.addView(faceView(a, dp(28)), FrameLayout.LayoutParams(dp(28), dp(28)))
        }

        fun bind(account: Account, focused: Boolean) {
            id = account.id
            bindFace()
            name.text = account.name
            chip.visibility = if (needsLogin[account.id] == true) View.VISIBLE else View.GONE
            // Replies waiting in accounts that are not on screen, on the top bar.
            val waiting = if (index == 0) accounts.filter { it.id !in visibleIds() }.sumOf { unread[it.id] ?: 0 } else 0
            badge.text = if (waiting > 99) "99+" else "$waiting"
            badge.visibility = if (waiting > 0) View.VISIBLE else View.GONE
            split.visibility = if (index == 0 && accounts.size > 1) View.VISIBLE else View.GONE
            split.setImageResource(if (stacked) R.drawable.ic_stacked else R.drawable.ic_single)
            split.contentDescription = if (stacked) "Show one account" else "Show two at once"
            if (Build.VERSION.SDK_INT >= 26) split.tooltipText = split.contentDescription
            split.imageTintList = ColorStateList.valueOf(color(if (stacked) TEXT else MUTED))
            line.setBackgroundColor(color(if (focused) ACCENT else LINE))
            nav()
        }

        /** Back and forward are dimmed when there is nowhere to go. */
        fun nav() {
            val v = id?.let { views[it] }
            back.isEnabled = v?.canGoBack() == true; back.alpha = if (back.isEnabled) 1f else 0.35f
            forward.isEnabled = v?.canGoForward() == true; forward.alpha = if (forward.isEnabled) 1f else 0.35f
        }
    }

    private fun render() {
        val shown = visibleIds().mapNotNull { id -> accounts.find { it.id == id } }
        bars.forEachIndexed { i, b ->
            val acc = shown.getOrNull(i)
            if (acc == null) { b.view.visibility = View.GONE; b.id = null } else { b.bind(acc, stacked && acc.id == (focus?.takeIf { it in visibleIds() } ?: current)); b.view.visibility = View.VISIBLE }
        }
        empty.visibility = if (accounts.isEmpty()) View.VISIBLE else View.GONE
        place(false)
    }

    /**
     * Lays out the account on screen (or two, one above the other), each under its bar; the others stay alive
     * behind, invisible. `animate`: the panes glide to their new size and the newcomer fades in.
     */
    private fun place(animate: Boolean) {
        val h = stage.height
        if (h == 0) return
        if (animate) TransitionManager.beginDelayedTransition(stage, TransitionSet().apply {
            addTransition(ChangeBounds()); addTransition(Fade())
            ordering = TransitionSet.ORDERING_TOGETHER; duration = 260; interpolator = EASE
        })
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
            if (lp.topMargin != i * paneH) { lp.topMargin = i * paneH; b.view.layoutParams = lp }
            b.view.bringToFront()
        }
    }

    // ---------- menus: one look, a soft open and close ----------

    /** Opens a card under `anchor` (its start edge, or its end edge with `alignEnd`); a tap outside closes it. */
    private fun showPopover(anchor: View, alignEnd: Boolean, fill: (LinearLayout) -> Unit) {
        closePopover(false)
        val scrim = FrameLayout(this).apply { setBackgroundColor(Color.parseColor("#66000000")); alpha = 0f; setOnClickListener { closePopover() } }
        val list = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(0, dp(6), 0, dp(6)) }
        fill(list)
        val card = ScrollView(this).apply {
            background = rounded(CARD, 16, LINE); elevation = dp(12).toFloat(); clipToOutline = true; isVerticalScrollBarEnabled = false
            addView(list)
        }
        val at = IntArray(2).also { anchor.getLocationInWindow(it) }
        val base = IntArray(2).also { root.getLocationInWindow(it) }
        val width = dp(264).coerceAtMost(root.width - dp(16))
        val maxH = (root.height * 0.62).toInt()
        list.measure(View.MeasureSpec.makeMeasureSpec(width, View.MeasureSpec.EXACTLY), View.MeasureSpec.UNSPECIFIED)
        val lp = FrameLayout.LayoutParams(width, list.measuredHeight.coerceAtMost(maxH)).apply {
            topMargin = at[1] - base[1] + anchor.height + dp(4) - root.paddingTop
            leftMargin = if (alignEnd) (at[0] - base[0] + anchor.width - width).coerceAtLeast(dp(8)) else (at[0] - base[0]).coerceAtLeast(dp(8))
            leftMargin = leftMargin.coerceAtMost(root.width - root.paddingLeft - root.paddingRight - width - dp(8))
        }
        scrim.addView(card, lp)
        root.addView(scrim, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        popover = scrim
        card.pivotX = if (alignEnd) width.toFloat() else 0f; card.pivotY = 0f
        card.alpha = 0f; card.scaleX = 0.94f; card.scaleY = 0.94f; card.translationY = -dp(6).toFloat()
        scrim.animate().alpha(1f).setDuration(160).setInterpolator(EASE).start()
        card.animate().alpha(1f).scaleX(1f).scaleY(1f).translationY(0f).setDuration(200).setInterpolator(EASE).withLayer().start()
    }

    private fun closePopover(animate: Boolean = true) {
        val p = popover ?: return
        popover = null
        if (!animate) { root.removeView(p); return }
        p.animate().alpha(0f).setDuration(130).setInterpolator(EASE).withEndAction { root.removeView(p) }.start()
    }

    /** One row of a menu: an optional leading view, the text, an optional trailing view. */
    private fun menuRow(list: LinearLayout, text: String, lead: View? = null, trail: View? = null, muted: Boolean = false,
                        onLong: (() -> Unit)? = null, onClick: (() -> Unit)?) {
        val row = LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL; setPadding(dp(14), 0, dp(14), 0); minimumHeight = dp(if (lead != null) 52 else 44)
            if (lead != null) addView(lead)
            addView(TextView(context).apply {
                this.text = text; textSize = 15f; setTextColor(color(if (muted) MUTED else TEXT)); maxLines = 1; ellipsize = TextUtils.TruncateAt.END
                setPadding(if (lead != null) dp(12) else 0, 0, dp(8), 0)
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            if (trail != null) addView(trail)
            if (onClick != null) { ripple(this, false); setOnClickListener { closePopover(); onClick() } }
            if (onLong != null) setOnLongClickListener { closePopover(); onLong(); true }
        }
        list.addView(row, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
    }

    private fun menuLine(list: LinearLayout) =
        list.addView(View(this).apply { setBackgroundColor(color(LINE)) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1)).apply { setMargins(0, dp(6), 0, dp(6)) })

    /** The accounts, to show in pane `index`, and "Add account". Long-press an account for its own menu. */
    private fun accountPicker(index: Int, anchor: View) {
        val here = visibleIds().getOrNull(index)
        showPopover(anchor, false) { list ->
            accounts.forEachIndexed { i, a ->
                val face = FrameLayout(this).apply { addView(faceView(a, dp(32)), FrameLayout.LayoutParams(dp(32), dp(32))) }
                face.layoutParams = LinearLayout.LayoutParams(dp(32), dp(32))
                val trail = LinearLayout(this).apply {
                    gravity = Gravity.CENTER_VERTICAL
                    if (needsLogin[a.id] == true) addView(TextView(context).apply { text = "Sign in"; textSize = 12f; setTextColor(color(AMBER)); setPadding(dp(6), 0, dp(6), 0) })
                    unread[a.id]?.takeIf { it > 0 }?.let { n ->
                        addView(TextView(context).apply {
                            text = if (n > 99) "99+" else "$n"; textSize = 11f; setTextColor(Color.WHITE); gravity = Gravity.CENTER
                            setPadding(dp(6), 0, dp(6), 0); minWidth = dp(20); background = rounded(RED, 10)
                        }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, dp(20)))
                    }
                    if (a.id == here) addView(ImageView(context).apply { setImageResource(R.drawable.ic_check); imageTintList = ColorStateList.valueOf(color(ACCENT)) },
                        LinearLayout.LayoutParams(dp(20), dp(20)).apply { marginStart = dp(6) })
                }
                menuRow(list, a.name, face, trail, onLong = { accountMenu(a, i) }) { showIn(index, a.id) }
            }
            menuLine(list)
            val plus = ImageView(this).apply {
                setImageResource(R.drawable.ic_plus); imageTintList = ColorStateList.valueOf(color(MUTED)); setPadding(dp(5), dp(5), dp(5), dp(5))
                background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setStroke(dp(1), color(LINE)) }
                layoutParams = LinearLayout.LayoutParams(dp(32), dp(32))
            }
            menuRow(list, "Add account", plus) { addDialog() }
        }
    }

    /** Puts account `id` in pane `index`; if it is already in the other pane, the two swap. */
    private fun showIn(index: Int, id: String) {
        if (index == 0) {
            if (stacked && id == second) second = current
            current = id
        } else {
            if (id == current) current = second
            second = id
        }
        clearVisible(); save(); render(); place(true)
    }

    /** The ⋯ menu of a pane: Muse home, one or two at once, and the account itself. */
    private fun paneMenu(id: String, anchor: View) {
        val a = accounts.find { it.id == id } ?: return
        val i = accounts.indexOf(a)
        showPopover(anchor, true) { list ->
            menuRow(list, "Muse home") { views[id]?.loadUrl("https://muse.ai/") }
            if (accounts.size > 1) menuRow(list, if (stacked) "Show only ${a.name}" else "Show two at once") { focus = id; if (!stacked) current = id; toggleStacked() }
            menuLine(list)
            menuRow(list, "Rename") { addDialog(a) }
            menuRow(list, "Change colour") { a.color = palette[(palette.indexOf(a.color) + 1).mod(palette.size)]; save(); render(); bars.forEach { it.bindFace(true) } }
            menuRow(list, "Remove…") { confirmRemove(a) }
            menuLine(list)
            menuRow(list, "MultiMuse ${packageManager.getPackageInfo(packageName, 0).versionName}", muted = true, onClick = null)
            i.hashCode()
        }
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
        if (stacked) focus?.takeIf { it in visibleIds() }?.let { current = it } // one account: the one you were using
        stacked = !stacked
        focus = current
        if (stacked && (second == null || second == current || accounts.none { it.id == second })) second = accounts.firstOrNull { it.id != current }?.id
        clearVisible()
        save()
        render()
        place(true)
    }

    private fun addDialog(edit: Account? = null) {
        val input = EditText(this).apply {
            hint = "Work, Personal, Research…"; setText(edit?.name ?: ""); setSingleLine(); filters = arrayOf(InputFilter.LengthFilter(40))
        }
        val box = FrameLayout(this).apply { setPadding(dp(20), dp(8), dp(20), 0); addView(input) }
        AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert).setTitle(if (edit == null) "Add a Muse account" else "Rename account").setView(box)
            .setPositiveButton(if (edit == null) "Add" else "Save") { _, _ ->
                val name = input.text.toString().trim().ifEmpty { return@setPositiveButton }
                if (edit != null) { edit.name = name; bars.forEach { it.bindFace(true) } } else {
                    val a = Account(UUID.randomUUID().toString().take(8), name, palette[accounts.size % palette.size], UUID.randomUUID().toString())
                    accounts += a
                    openView(a)
                    if (stacked) second = current
                    current = a.id
                }
                save(); render(); place(edit == null)
            }.setNegativeButton("Cancel", null).show()
    }

    private fun accountMenu(a: Account, index: Int) {
        AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert).setTitle(a.name).setItems(arrayOf("Rename", "Change colour", "Reload", "Remove")) { _, which ->
            when (which) {
                0 -> addDialog(a)
                1 -> { a.color = palette[(palette.indexOf(a.color) + 1).mod(palette.size)]; save(); render(); bars.forEach { it.bindFace(true) } }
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
        if (current == a.id) current = accounts.firstOrNull { it.id != second }?.id ?: accounts.firstOrNull()?.id
        if (second == a.id || second == current) second = null
        if (accounts.size < 2) stacked = false
        if (stacked && second == null) second = accounts.firstOrNull { it.id != current }?.id
        save(); render()
    }
}
