package org.jokogames.projectracing;

import android.os.Bundle;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowManager;

import androidx.core.graphics.Insets;
import androidx.core.view.ViewCompat;
import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import com.google.androidgamesdk.GameActivity;

/**
 * The game, full screen: GameActivity hands its surface and its input to the native library
 * (android_main in android/src/lib.rs), which runs the same game as the desktop program.
 */
public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("racing_android");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        // A race is not a reason for the screen to go dark.
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        hideSystemBars();
        View decor = getWindow().getDecorView();
        ViewCompat.setOnApplyWindowInsetsListener(decor, (view, insets) -> {
            Insets cut = insets.getInsets(WindowInsetsCompat.Type.displayCutout());
            float density = getResources().getDisplayMetrics().density;
            safeInsets = new float[] {
                cut.top / density, cut.right / density, cut.bottom / density, cut.left / density
            };
            return ViewCompat.onApplyWindowInsets(view, insets);
        });
    }

    /** What the camera's cutout takes from each edge, in logical pixels: top, right, bottom, left. */
    private volatile float[] safeInsets = new float[4];

    /** Read by the game (client/src/phone.rs). */
    public float safeInset(int side) {
        return safeInsets[side];
    }

    /** Asked for by the game (client/src/phone.rs), when the player turned the vibration on. */
    public void vibrate(int milliseconds) {
        Vibrator vibrator = (Vibrator) getSystemService(VIBRATOR_SERVICE);
        if (vibrator != null) {
            vibrator.vibrate(VibrationEffect.createOneShot(
                    milliseconds, VibrationEffect.DEFAULT_AMPLITUDE));
        }
    }

    /**
     * Back is Escape to the game: it opens the menu over a race and closes a dialog, where Android
     * would have closed the app on a thumb brushing the edge of the screen.
     */
    
    public boolean dispatchKeyEvent(KeyEvent event) {
        if (event.getKeyCode() != KeyEvent.KEYCODE_BACK) {
            return super.dispatchKeyEvent(event);
        }
        super.dispatchKeyEvent(new KeyEvent(
                event.getDownTime(), event.getEventTime(), event.getAction(),
                KeyEvent.KEYCODE_ESCAPE, event.getRepeatCount(), event.getMetaState(),
                event.getDeviceId(), event.getScanCode(), event.getFlags(), event.getSource()));
        return true;
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemBars();
        }
    }

    /** The status and navigation bars out of the way, a swipe from the edge bringing them back. */
    private void hideSystemBars() {
        View decor = getWindow().getDecorView();
        WindowCompat.setDecorFitsSystemWindows(getWindow(), false);
        WindowInsetsControllerCompat controller = WindowCompat.getInsetsController(getWindow(), decor);
        controller.hide(WindowInsetsCompat.Type.systemBars());
        controller.setSystemBarsBehavior(
                WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
    }
}
