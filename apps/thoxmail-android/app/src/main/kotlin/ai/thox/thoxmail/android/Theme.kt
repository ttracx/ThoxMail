// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
package ai.thox.thoxmail.android

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color

internal val LightColors: ColorScheme = lightColorScheme(
    primary = Color(0xFF047C3D),
    onPrimary = Color(0xFFFFFFFF),
    primaryContainer = Color(0xFFD3EFDF),
    onPrimaryContainer = Color(0xFF024020),
    secondary = Color(0xFF52525B),
    onSecondary = Color(0xFFFFFFFF),
    secondaryContainer = Color(0xFFE7F6EE),
    onSecondaryContainer = Color(0xFF036030),
    background = Color(0xFFFAFAFA),
    onBackground = Color(0xFF09090B),
    surface = Color(0xFFFAFAFA),
    onSurface = Color(0xFF09090B),
    surfaceVariant = Color(0xFFE4E4E7),
    onSurfaceVariant = Color(0xFF52525B),
    surfaceContainerLowest = Color(0xFFFFFFFF),
    surfaceContainerLow = Color(0xFFF7F7F8),
    surfaceContainer = Color(0xFFF4F4F5),
    surfaceContainerHigh = Color(0xFFEEEEF0),
    surfaceContainerHighest = Color(0xFFE4E4E7),
    outline = Color(0xFF71717A),
    outlineVariant = Color(0xFFD4D4D8),
)

internal val DarkColors: ColorScheme = darkColorScheme(
    primary = Color(0xFF05A451),
    onPrimary = Color(0xFF09090B),
    primaryContainer = Color(0xFF12321F),
    onPrimaryContainer = Color(0xFFBFF0D3),
    secondary = Color(0xFFA1A1AA),
    onSecondary = Color(0xFF18181B),
    secondaryContainer = Color(0xFF14361F),
    onSecondaryContainer = Color(0xFFBFF0D3),
    background = Color(0xFF09090B),
    onBackground = Color(0xFFFAFAFA),
    surface = Color(0xFF09090B),
    onSurface = Color(0xFFFAFAFA),
    surfaceVariant = Color(0xFF3F3F46),
    onSurfaceVariant = Color(0xFFA1A1AA),
    surfaceContainerLowest = Color(0xFF050506),
    surfaceContainerLow = Color(0xFF111113),
    surfaceContainer = Color(0xFF18181B),
    surfaceContainerHigh = Color(0xFF212124),
    surfaceContainerHighest = Color(0xFF27272A),
    outline = Color(0xFF7C7C86),
    outlineVariant = Color(0xFF3F3F46),
)

/** Whether the app is dark, as [ThoxMailTheme] set it; null outside it. */
private val LocalDark = staticCompositionLocalOf<Boolean?> { null }

/** Whether the app is dark now: the owner's choice, which every screen follows, not the phone's setting. */
@Composable
internal fun appIsDark(): Boolean = LocalDark.current ?: isSystemInDarkTheme()

/** The app's colours: light or dark as [dark] says (the owner's choice, resolved against the system's). */
@Composable
internal fun ThoxMailTheme(dark: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    CompositionLocalProvider(LocalDark provides dark) {
        MaterialTheme(colorScheme = if (dark) DarkColors else LightColors, content = content)
    }
}
