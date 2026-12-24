package org.lvhllc.promethean

import android.app.Activity
import android.os.Bundle
import android.widget.TextView

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val view = TextView(this).apply {
            text = "Promethean — Reality-Anchored Node (NotLiveUnauthenticated)"
            setPadding(48, 96, 48, 48)
        }
        setContentView(view)
    }
}
