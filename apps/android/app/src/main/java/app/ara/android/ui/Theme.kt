package app.ara.android.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.ara.android.ThemeMode

@Immutable
data class AraColors(
    val backdrop: Color,
    val card: Color,
    val raised: Color,
    val field: Color,
    val text: Color,
    val text2: Color,
    val text3: Color,
    val hover: Color,
    val separator: Color,
    val ring: Color,
    val scrim: Color,
    val accent: Color,
)

private val LightColors = AraColors(
    backdrop = Color(0xFFF7F5F0),
    card = Color(0xFFFFFFFF),
    raised = Color(0xFFFFFFFF),
    field = Color(0x0D090B0C),
    text = Color(0xFF090B0C),
    text2 = Color(0xFF737373),
    text3 = Color(0xFFA1A1A1),
    hover = Color(0x0D090B0C),
    separator = Color(0x14090B0C),
    ring = Color(0x1F0A0A0A),
    scrim = Color(0x33000000),
    accent = Color(0xFF3B82F6),
)

private val DarkColors = AraColors(
    backdrop = Color(0xFF181818),
    card = Color(0xFF1B1B1B),
    raised = Color(0xFF242424),
    field = Color(0x0FFFFFFF),
    text = Color(0xFFEDEDED),
    text2 = Color(0xFFA1A1A1),
    text3 = Color(0xFF6F6F6F),
    hover = Color(0x12FFFFFF),
    separator = Color(0x14FFFFFF),
    ring = Color(0x1AFFFFFF),
    scrim = Color(0x66000000),
    accent = Color(0xFF3B82F6),
)

val LocalAra = staticCompositionLocalOf { LightColors }

@Composable
fun AraTheme(mode: ThemeMode, content: @Composable () -> Unit) {
    val dark = when (mode) {
        ThemeMode.SYSTEM -> isSystemInDarkTheme()
        ThemeMode.LIGHT -> false
        ThemeMode.DARK -> true
    }
    val colors = if (dark) DarkColors else LightColors
    val scheme = if (dark) {
        darkColorScheme(
            primary = colors.accent,
            background = colors.backdrop,
            surface = colors.card,
            onSurface = colors.text,
            onBackground = colors.text,
        )
    } else {
        lightColorScheme(
            primary = colors.accent,
            background = colors.backdrop,
            surface = colors.card,
            onSurface = colors.text,
            onBackground = colors.text,
        )
    }
    CompositionLocalProvider(LocalAra provides colors) {
        MaterialTheme(
            colorScheme = scheme,
            typography = Typography(
                titleLarge = TextStyle(
                    fontFamily = FontFamily.SansSerif,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 20.sp,
                ),
                titleMedium = TextStyle(
                    fontFamily = FontFamily.SansSerif,
                    fontWeight = FontWeight.Medium,
                    fontSize = 15.sp,
                ),
                bodyLarge = TextStyle(
                    fontFamily = FontFamily.SansSerif,
                    fontSize = 15.sp,
                ),
                bodyMedium = TextStyle(
                    fontFamily = FontFamily.SansSerif,
                    fontSize = 13.sp,
                ),
                labelSmall = TextStyle(
                    fontFamily = FontFamily.SansSerif,
                    fontWeight = FontWeight.Medium,
                    fontSize = 11.sp,
                    letterSpacing = 0.4.sp,
                ),
            ),
            shapes = Shapes(
                extraSmall = RoundedCornerShape(8.dp),
                small = RoundedCornerShape(10.dp),
                medium = RoundedCornerShape(12.dp),
                large = RoundedCornerShape(16.dp),
            ),
            content = content,
        )
    }
}
