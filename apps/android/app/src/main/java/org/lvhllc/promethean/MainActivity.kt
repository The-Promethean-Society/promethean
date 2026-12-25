package org.lvhllc.promethean

import android.app.Activity
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.os.Bundle
import android.view.MotionEvent
import android.view.View
import java.security.MessageDigest
import java.security.SecureRandom
import kotlin.math.cos
import kotlin.math.sin

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(ParticleCloudView(this))
    }
}

private data class Particle(
    var angle: Double,
    var radius: Float,
    var speed: Double,
    var size: Float,
    var hue: Float,
)

private class ParticleCloudView(context: Context) : View(context) {
    private val rng = SecureRandom()
    private val md = MessageDigest.getInstance("SHA-256")
    private val particles = List(180) {
        Particle(
            angle = rng.nextDouble() * Math.PI * 2.0,
            radius = 0.08f + rng.nextFloat() * 0.36f,
            speed = (rng.nextDouble() - 0.5) * 0.035,
            size = 3f + rng.nextFloat() * 7f,
            hue = 170f + rng.nextFloat() * 65f,
        )
    }

    private val bgPaint = Paint().apply { color = Color.rgb(7, 11, 18) }
    private val particlePaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.argb(220, 190, 235, 255)
        textSize = 36f
        isFakeBoldText = true
    }
    private val subPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.argb(170, 140, 180, 210)
        textSize = 26f
    }

    private var epoch = 0L
    private var digestHex = "0000000000000000"
    private var touchX = 0f
    private var touchY = 0f
    private var lastTouchNanos = 0L

    override fun onTouchEvent(event: MotionEvent): Boolean {
        touchX = event.x
        touchY = event.y
        lastTouchNanos = System.nanoTime()
        reseedEntropy("touch")
        return true
    }

    private fun reseedEntropy(tag: String) {
        val raw = "$tag:${System.nanoTime()}:$touchX:$touchY:${rng.nextLong()}".toByteArray()
        val digest = md.digest(raw)
        digestHex = digest.take(8).joinToString("") { "%02x".format(it) }
        epoch++
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val w = width.toFloat()
        val h = height.toFloat()
        val cx = w / 2f
        val cy = h / 2f
        val minDim = minOf(w, h)

        canvas.drawRect(0f, 0f, w, h, bgPaint)

        if (epoch == 0L || System.nanoTime() - lastTouchNanos > 850_000_000L) {
            reseedEntropy("frame")
            lastTouchNanos = System.nanoTime()
        }

        for (p in particles) {
            p.angle += p.speed
            val jitter = ((rng.nextFloat() - 0.5f) * 0.008f)
            val r = (p.radius + jitter).coerceIn(0.05f, 0.48f) * minDim
            val x = cx + (cos(p.angle) * r).toFloat()
            val y = cy + (sin(p.angle) * r).toFloat()
            particlePaint.color = Color.HSVToColor(190, floatArrayOf(p.hue, 0.72f, 0.96f))
            canvas.drawCircle(x, y, p.size, particlePaint)
        }

        canvas.drawText("PROM Live-Entropy Particle Cloud", 48f, 96f, textPaint)
        canvas.drawText("epoch: $epoch   digest: $digestHex…", 48f, 140f, subPaint)
        canvas.drawText("Touch anywhere to inject kinetic entropy", 48f, h - 64f, subPaint)

        postInvalidateOnAnimation()
    }
}
