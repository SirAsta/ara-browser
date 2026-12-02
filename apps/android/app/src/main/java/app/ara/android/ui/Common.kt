package app.ara.android.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.ara.android.UrlKit
import app.ara.android.WebHost
import java.util.concurrent.TimeUnit

private val faviconPalette = listOf(
    Color(0xFF5B8DEF),
    Color(0xFF6FA8DC),
    Color(0xFF8BC48A),
    Color(0xFFD98F8F),
    Color(0xFFB48FD9),
    Color(0xFFD9B45C),
)

fun paletteColor(host: String): Color =
    faviconPalette[Math.floorMod(host.hashCode(), faviconPalette.size)]

fun parseAccent(value: String, fallback: Color): Color =
    runCatching { Color(android.graphics.Color.parseColor(value)) }.getOrDefault(fallback)

fun hostLabel(url: String): String = UrlKit.hostOf(url).removePrefix("www.")

fun pathLabel(url: String): String {
    if (!url.startsWith("http://") && !url.startsWith("https://")) return ""
    val path = UrlKit.pathOf(url)
    val query = if (url.substringAfter('?', "").isNotEmpty()) "?…" else ""
    return if (path == "/") query else path + query
}

fun agoLabel(timestamp: Long): String {
    val minutes = TimeUnit.MILLISECONDS.toMinutes(System.currentTimeMillis() - timestamp)
    return when {
        minutes < 1 -> "just now"
        minutes < 60 -> "$minutes min ago"
        minutes < 60 * 24 -> {
            val hours = (minutes / 60).toInt()
            if (hours == 1) "an hour ago" else "$hours hours ago"
        }
        else -> {
            val days = (minutes / (60 * 24)).toInt()
            if (days == 1) "yesterday" else "$days days ago"
        }
    }
}

@Composable
fun Mark(size: Dp) {
    Canvas(Modifier.size(size)) {
        val side = this.size.minDimension
        drawRoundRect(
            brush = Brush.verticalGradient(
                listOf(Color(0xFFF7D58A), Color(0xFFF0A85E), Color(0xFFD9674A)),
            ),
            size = Size(side, side),
            cornerRadius = CornerRadius(side * 0.19f, side * 0.19f),
        )
        drawArc(
            color = Color(0xFFFFFDF7),
            startAngle = 180f,
            sweepAngle = 180f,
            useCenter = true,
            topLeft = Offset(side * 0.28f, side * 0.33f),
            size = Size(side * 0.44f, side * 0.44f),
        )
        drawRoundRect(
            color = Color(0xEBFFFDF7),
            topLeft = Offset(side * 0.23f, side * 0.61f),
            size = Size(side * 0.54f, side * 0.035f),
            cornerRadius = CornerRadius(side * 0.018f),
        )
        drawRoundRect(
            color = Color(0x99FFFDF7),
            topLeft = Offset(side * 0.32f, side * 0.69f),
            size = Size(side * 0.36f, side * 0.03f),
            cornerRadius = CornerRadius(side * 0.015f),
        )
    }
}

@Composable
fun Favicon(url: String, host: WebHost, size: Dp) {
    val hostName = remember(url) { UrlKit.hostOf(url) }
    val bitmap = remember(hostName, host.iconTick) { host.icon(hostName) }
    val corner = RoundedCornerShape(size * 0.22f)
    if (bitmap != null) {
        Image(
            bitmap = bitmap.asImageBitmap(),
            contentDescription = null,
            contentScale = ContentScale.Fit,
            modifier = Modifier.size(size).clip(corner),
        )
    } else {
        Box(
            modifier = Modifier.size(size).clip(corner).background(paletteColor(hostName)),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = hostName.take(1).uppercase().ifEmpty { "?" },
                color = Color.White,
                fontSize = (size.value * 0.4f).sp,
                fontWeight = FontWeight.SemiBold,
                maxLines = 1,
            )
        }
    }
}

@Composable
fun IconAction(icon: ImageVector, label: String, onClick: () -> Unit, tint: Color? = null) {
    IconButton(onClick = onClick, modifier = Modifier.size(40.dp)) {
        Icon(icon, contentDescription = label, tint = tint ?: LocalAra.current.text, modifier = Modifier.size(21.dp))
    }
}
