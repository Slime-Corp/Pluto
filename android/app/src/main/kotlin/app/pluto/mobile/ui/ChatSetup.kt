package app.pluto.mobile.ui

// Settings → Agents, search and tools: whether an agent can answer a chat, what searches the web for
// those that cannot, what chats may read (Connectors.kt) and use, and what they show and ask. Drawn plainly: its look is the
// next client's. An agent is installed and signed in to on the computer that it runs on.

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.pluto.core.AgentState
import app.pluto.core.ChatToolsView
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Sheet

@Composable
fun ChatSetupPage() {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    LaunchedEffect(Unit) { core.countChatSearches() }
    val view = remember(model.revision) { core.chatSetup() }
    PageFrame("Agents, search and tools") {
        GroupLabel("Your agents")
        Group {
            if (view.agents.isEmpty()) SetRow("bot", "No agent", detail = "Every agent is switched off on the computer.")
            for (agent in view.agents) {
                val ready = agent.state == AgentState.READY
                SetRow(
                    if (ready) "check" else "bot",
                    agent.name,
                    if (ready) "Try it" else null,
                    detail = agent.told,
                    mark = agent.mark,
                    onClick = if (ready) {
                        {
                            nav.reset()
                            val words = core.tryChatAgent(agent.instance)
                            if (model.texts["chat"].isNullOrBlank()) model.type("chat", words)
                        }
                    } else {
                        null
                    },
                )
            }
            SetRow("refresh-cw", if (view.checking) "Checking…" else "Check again", enabled = !view.checking, chevron = false) {
                core.checkChatAgents()
            }
        }
        PageNote("An agent is installed and signed in to on the computer: Pluto there, Settings → Personalization.")
        ConnectorsGroup()
        view.tools?.let { Tools(it) }
    }
}

@Composable
private fun Tools(tools: ChatToolsView) {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    val search = tools.search
    GroupLabel("Web search")
    Group {
        tools.choices?.let { choices ->
            SetRow("search", "Search engine", choices.engine) { nav.openSheet(Sheet.Setting("searchEngine")) }
        }
        SetRow("key-round", search.keyName, if (search.hasKey) "Saved" else "None") { nav.openSheet(Sheet.SearchKey) }
        tools.choices?.let { choices ->
            SetRow("chart-column", "Searches a month", choices.monthly, detail = search.used) {
                nav.openSheet(Sheet.MonthlySearches)
            }
            if (search.hasKey) {
                SetRow(
                    "refresh-cw",
                    if (search.trying) "Trying…" else "Try the search",
                    detail = search.tried ?: "Makes one search with your key.",
                    enabled = !search.trying,
                    chevron = false,
                ) { core.tryChatSearch() }
            }
        }
    }
    PageNote("For an agent that cannot search by itself. Claude, Codex and OpenCode use their own search, without a key.")
    tools.choices?.let { choices ->
        GroupLabel("What chats show and ask")
        Group {
            SetToggle(
                "gauge",
                "Show what each answer used",
                choices.showsUsage,
                detail = "Its tokens, and what they would cost at list prices",
            ) { core.setShowsUsage(it) }
            SetToggle(
                "file-search",
                "Ask before a deep research",
                choices.asksBeforeResearch,
                detail = "You read its plan, and start it",
            ) { core.setAsksBeforeResearch(it) }
        }
    }
    GroupLabel("What chats may use")
    Group {
        SetToggle(
            "link-2",
            "Account connectors",
            tools.connectors,
            detail = "Those of your Claude account, and the apps of your ChatGPT account",
        ) { core.setChatConnectors(it) }
        for (server in tools.servers) {
            SetToggle("wrench", server.name, server.ticked, detail = server.summary) {
                core.setChatServer(server.name, it)
            }
        }
    }
}

// The key of the search engine: typed here, kept by the server, never shown again.
@Composable
fun SearchKeySheet() {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    val links = LocalUriHandler.current
    val search = remember(model.revision) { core.chatSetup().tools?.search } ?: return
    // Not saved with the screen: Android would write it to the disk.
    var key by remember { mutableStateOf("") }
    val save = {
        if (key.isNotBlank()) {
            core.saveSearchKey(key.trim())
            nav.back()
        }
    }
    androidx.compose.foundation.layout.Box(Modifier.padding(horizontal = 20.dp)) {
        Inbox(
            key,
            { key = it },
            mono = true,
            hidden = true,
            hint = if (search.hasKey) "Another key" else "Your key",
            keyboard = KeyboardOptions(
                capitalization = KeyboardCapitalization.None,
                autoCorrectEnabled = false,
                keyboardType = KeyboardType.Password,
                imeAction = ImeAction.Done,
            ),
            onDone = save,
        )
    }
    SheetNote("The server keeps it on the computer. On an address in plain http, it crosses your network unencrypted.")
    Btn("Get a key", Modifier.padding(horizontal = 20.dp)) {
        runCatching { links.openUri(search.keysPage) }.onFailure { core.toast("No app opens this page") }
    }
    SheetActions {
        if (search.hasKey) {
            Btn("Remove", Modifier.weight(1f), tone = Tone.Danger) {
                core.saveSearchKey("")
                nav.back()
            }
        }
        Btn("Save", Modifier.weight(1f), tone = Tone.Primary, enabled = key.isNotBlank(), onClick = save)
    }
}

@Composable
fun MonthlySearchesSheet() {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    var searches by remember { mutableStateOf(core.chatSetup().tools?.choices?.monthly.orEmpty()) }
    var wrong by remember { mutableStateOf(false) }
    SField(searches, { searches = it }, "1000")
    if (wrong) SheetError("Write a number, such as 1000.")
    SheetNote("How many your plan covers. A chat tells you as you near it. 0 tells nothing.")
    SheetActions {
        Btn("Cancel", Modifier.weight(1f)) { nav.back() }
        Btn("Save", Modifier.weight(1f), tone = Tone.Primary) {
            wrong = !core.setMonthlySearches(searches)
            if (!wrong) nav.back()
        }
    }
}
