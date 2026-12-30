package app.pluto.mobile.ui

// The page of a document that an answer cites (`document_pages.rs`), shown full screen.

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Viewed
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

// Has the links to a page, in what `content` shows of `thread`, open that page.
@Composable
fun PageLinks(thread: String, content: @Composable () -> Unit) {
    val core = LocalModel.current.core
    val others = LocalUriHandler.current
    val links = remember(core, thread, others) {
        object : UriHandler {
            override fun openUri(uri: String) {
                if (!core.openDocumentPage(thread, uri)) others.openUri(uri)
            }
        }
    }
    CompositionLocalProvider(LocalUriHandler provides links, content)
}

// Shows the page that `thread` asked for once it came, while the thread is in sight.
@Composable
fun DocumentPages(thread: String) {
    val model = LocalModel.current
    val scope = rememberCoroutineScope()
    val decoding = remember { mutableStateOf<Job?>(null) }
    DisposableEffect(model.core) { onDispose { model.core.leaveDocumentPage() } }
    LaunchedEffect(model.revision) {
        val page = model.core.takeDocumentPage(thread) ?: return@LaunchedEffect
        // The page pressed last is the one that shows.
        decoding.value?.cancel()
        // Beyond this effect, which the next change stops.
        decoding.value = scope.launch {
            val image = withContext(Dispatchers.Default) { decodeImage(page.picture) }
            if (image == null) model.core.toast("This page cannot be shown")
            else model.viewer = Viewed(image, page.picture, page.title)
        }
    }
}
