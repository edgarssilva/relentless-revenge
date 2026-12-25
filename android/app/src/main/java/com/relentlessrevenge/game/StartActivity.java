package com.relentlessrevenge.game;

import android.app.Activity;
import android.app.ActivityManager;
import android.app.ApplicationExitInfo;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.util.ArrayDeque;

/** Starts the game, and when it crashed says why. The game has its own process, so this one stays. */
public class StartActivity extends Activity {
    private static final int LINES = 250;

    /** This file is there while the game is on the screen. Only a crash leaves it behind. */
    static File running(Activity activity) {
        return new File(activity.getFilesDir(), "running");
    }

    private boolean started;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        started = state != null && state.getBoolean("started");
    }

    @Override
    protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putBoolean("started", started);
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (running(this).exists()) {
            // The system needs a moment to write down what happened.
            getWindow().getDecorView().postDelayed(this::showReport, 1500);
        } else if (started) {
            finish();
        } else {
            play();
        }
    }

    private void play() {
        running(this).delete();
        started = true;
        startActivity(new Intent(this, MainActivity.class));
    }

    private void showReport() {
        String report = report();
        running(this).delete();

        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setFitsSystemWindows(true);
        page.setPadding(32, 32, 32, 32);

        TextView title = new TextView(this);
        title.setText("The game crashed. Copy this and send it to Claude.");
        title.setTextSize(18);
        page.addView(title);

        LinearLayout buttons = new LinearLayout(this);
        buttons.addView(button("Copy", view -> {
            getSystemService(ClipboardManager.class)
                    .setPrimaryClip(ClipData.newPlainText("Crash", report));
            ((Button) view).setText("Copied");
        }));
        buttons.addView(button("Share", view -> startActivity(Intent.createChooser(
                new Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, report),
                "Crash"))));
        buttons.addView(button("Start again", view -> play()));
        page.addView(buttons);

        TextView text = new TextView(this);
        text.setText(report);
        text.setTextSize(11);
        text.setTextIsSelectable(true);
        ScrollView scroll = new ScrollView(this);
        scroll.addView(text);
        page.addView(scroll);
        setContentView(page);
    }

    private Button button(String label, View.OnClickListener action) {
        Button button = new Button(this);
        button.setText(label);
        button.setOnClickListener(action);
        return button;
    }

    private String report() {
        StringBuilder report = new StringBuilder();
        report.append(Build.MANUFACTURER).append(' ').append(Build.MODEL)
                .append(", Android ").append(Build.VERSION.RELEASE)
                .append(", ").append(Build.HARDWARE);
        if (Build.VERSION.SDK_INT >= 31) {
            report.append(", ").append(Build.SOC_MANUFACTURER).append(' ').append(Build.SOC_MODEL);
        }
        report.append('\n');
        if (Build.VERSION.SDK_INT >= 30) {
            for (ApplicationExitInfo exit : getSystemService(ActivityManager.class)
                    .getHistoricalProcessExitReasons(null, 0, 5)) {
                if (exit.getProcessName().endsWith(":game")) {
                    report.append("Exit reason ").append(exit.getReason())
                            .append(", status ").append(exit.getStatus())
                            .append(", ").append(exit.getDescription()).append('\n');
                    break;
                }
            }
        }
        report.append('\n');
        // An app may only read what it wrote itself, which is all that is needed.
        ArrayDeque<String> lines = new ArrayDeque<>();
        try {
            Process log = new ProcessBuilder("logcat", "-d", "-b", "main,crash", "-v", "tag")
                    .redirectErrorStream(true).start();
            try (BufferedReader reader =
                         new BufferedReader(new InputStreamReader(log.getInputStream()))) {
                String line;
                while ((line = reader.readLine()) != null) {
                    // Bevy writes everything twice, the other one is easier to read.
                    if (line.contains("/event ") || line.contains("/log event")) {
                        continue;
                    }
                    lines.add(line.replaceAll("\u001B\\[[0-9;]*m", ""));
                    if (lines.size() > LINES) {
                        lines.remove();
                    }
                }
            }
        } catch (Exception problem) {
            lines.add("No log: " + problem);
        }
        for (String line : lines) {
            report.append(line).append('\n');
        }
        return report.toString();
    }
}
