package com.example.app

import android.graphics.Bitmap
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient

// wry's webview client with the one thing it lacks: the page's renderer
// gone, crashed or ended by the system for memory, handed to `gone`, where
// unhandled Android's WebView ends the whole app (an islands app on this
// stack, WebView 134's crash at a turn, 2026-11-23; wry#1901, open). Every
// method wry's client overrides passed on to it unchanged, a test in
// src/lib.rs holding the two lists the same
// (`the_render_guard_passes_on_all_of_wrys_client`).
class RenderGuard(
  private val wry: WebViewClient,
  private val gone: (WebView, RenderProcessGoneDetail) -> Boolean,
) : WebViewClient() {
  override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? =
    wry.shouldInterceptRequest(view, request)

  override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean =
    wry.shouldOverrideUrlLoading(view, request)

  override fun onPageStarted(view: WebView, url: String, favicon: Bitmap?) =
    wry.onPageStarted(view, url, favicon)

  override fun onPageFinished(view: WebView, url: String) = wry.onPageFinished(view, url)

  override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) =
    wry.onReceivedError(view, request, error)

  override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean =
    gone(view, detail)
}
