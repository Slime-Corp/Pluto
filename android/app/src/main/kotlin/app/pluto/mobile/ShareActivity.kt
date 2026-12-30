package app.pluto.mobile

// A page that another app shares: Pluto's own screen opens on the form that has the Bot watch it.
// Nothing shows here, and nothing but the shared text is read of what any app may send.

import android.app.Activity
import android.content.Intent
import android.os.Bundle

class ShareActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val text = intent?.takeIf { it.action == Intent.ACTION_SEND }?.getCharSequenceExtra(Intent.EXTRA_TEXT)
        if (text != null) {
            val model = (application as PlutoApplication).model
            model.core.botShare(intent.getStringExtra(Intent.EXTRA_SUBJECT), text.toString())
            startActivity(
                Intent(this, MainActivity::class.java)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP),
            )
        }
        finish()
    }
}
