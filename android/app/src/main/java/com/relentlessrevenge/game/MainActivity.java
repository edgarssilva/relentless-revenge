package com.relentlessrevenge.game;

import android.app.NativeActivity;
import android.os.Bundle;
import android.system.ErrnoException;
import android.system.Os;
import android.view.View;
import android.view.WindowManager;

import java.io.File;
import java.io.IOException;

public class MainActivity extends NativeActivity {
    static {
        try {
            Os.setenv("RUST_BACKTRACE", "1", true);
        } catch (ErrnoException ignored) {
            // Only the report of a crash gets shorter.
        }
    }

    @Override
    protected void onCreate(Bundle state) {
        mark(true);
        System.loadLibrary("isometric");
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
    }

    @Override
    protected void onStart() {
        super.onStart();
        mark(true);
    }

    @Override
    protected void onStop() {
        super.onStop();
        mark(false);
    }

    /** Tells StartActivity whether the game was on the screen when it ended. */
    private void mark(boolean running) {
        File file = StartActivity.running(this);
        try {
            if (running) {
                file.createNewFile();
            } else {
                file.delete();
            }
        } catch (IOException ignored) {
            // Then a crash goes without a report.
        }
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_FULLSCREEN);
        }
    }

    // The game can only start once in a process, so opening it again needs a new one.
    @Override
    protected void onDestroy() {
        super.onDestroy();
        System.exit(0);
    }
}
