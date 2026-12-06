package com.strt1.krrnl.fpsprofiles;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

public final class MainActivity extends Activity {
    private static final int INK = Color.rgb(25, 38, 64);
    private static final int MUTED = Color.rgb(98, 112, 137);
    private static final int ACCENT = Color.rgb(42, 91, 214);
    private static final int SURFACE = Color.WHITE;
    private static final int CANVAS = Color.rgb(243, 246, 252);
    private static final Profile[] PROFILES = {
            new Profile(90, "1:1:0:45:90"),
            new Profile(120, "1:1:0:60:120"),
            new Profile(144, "1:1:0:72:144")
    };

    private LinearLayout profileChoices;
    private TextView selectedProfile;
    private TextView configValue;
    private TextView copyButton;
    private int selectedIndex;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().setStatusBarColor(CANVAS);
        getWindow().setNavigationBarColor(CANVAS);
        getWindow().getDecorView().setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
        setContentView(createContent());
        updateProfile();
    }

    private View createContent() {
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        scroll.setBackgroundColor(CANVAS);

        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setPadding(dp(24), dp(28), dp(24), dp(28));
        scroll.addView(page);

        TextView eyebrow = text("DEVICE PROFILE  /  SDM865", 12, ACCENT, true);
        page.addView(eyebrow, bottomMargin(12));

        TextView title = text("FPS Profiles", 30, INK, true);
        page.addView(title, bottomMargin(8));

        TextView intro = text(
                "Pilih profil frame interpolation yang tercantum di SKILL.md.",
                15, MUTED, false);
        page.addView(intro, bottomMargin(24));

        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setPadding(dp(18), dp(18), dp(18), dp(18));
        card.setBackground(rounded(SURFACE, 20));
        page.addView(card, bottomMargin(16));

        TextView section = text("Target FPS", 16, INK, true);
        card.addView(section, bottomMargin(14));

        LinearLayout choices = new LinearLayout(this);
        choices.setOrientation(LinearLayout.HORIZONTAL);
        profileChoices = choices;
        card.addView(choices, bottomMargin(18));
        for (int i = 0; i < PROFILES.length; i++) {
            final int index = i;
            TextView choice = text("", 15, INK, true);
            choice.setGravity(Gravity.CENTER);
            choice.setOnClickListener(v -> {
                selectedIndex = index;
                updateProfile();
            });
            LinearLayout.LayoutParams choiceParams = new LinearLayout.LayoutParams(
                    0, dp(48), 1f);
            if (i > 0) {
                choiceParams.leftMargin = dp(8);
            }
            choices.addView(choice, choiceParams);
        }

        TextView keyLabel = text("CONFIGURATION KEY", 11, MUTED, true);
        card.addView(keyLabel, bottomMargin(6));

        TextView keyValue = text("gamecube_frame_interpolation_key", 13, INK, false);
        keyValue.setTypeface(Typeface.MONOSPACE);
        card.addView(keyValue, bottomMargin(14));

        TextView valueLabel = text("VALUE", 11, MUTED, true);
        card.addView(valueLabel, bottomMargin(6));

        configValue = text("", 22, ACCENT, true);
        configValue.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        card.addView(configValue, bottomMargin(16));

        selectedProfile = text("", 13, MUTED, false);
        card.addView(selectedProfile, bottomMargin(16));

        copyButton = text("Salin konfigurasi", 15, Color.WHITE, true);
        copyButton.setGravity(Gravity.CENTER);
        copyButton.setBackground(rounded(ACCENT, 14));
        copyButton.setPadding(dp(16), 0, dp(16), 0);
        copyButton.setOnClickListener(v -> copyConfiguration());
        card.addView(copyButton, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, dp(50)));

        LinearLayout notice = new LinearLayout(this);
        notice.setOrientation(LinearLayout.VERTICAL);
        notice.setPadding(dp(16), dp(15), dp(16), dp(15));
        notice.setBackground(rounded(Color.rgb(231, 239, 255), 16));
        page.addView(notice);

        TextView noticeTitle = text("Penerapan manual", 14, INK, true);
        notice.addView(noticeTitle, bottomMargin(5));
        TextView noticeBody = text(
                "Aplikasi ini hanya menyiapkan dan menyalin profil. Tempelkan nilai pada "
                        + "aplikasi target yang mendukung key tersebut. Profil tidak mengubah "
                        + "game, refresh rate, atau setelan perangkat secara otomatis.",
                13, MUTED, false);
        noticeBody.setLineSpacing(dp(3), 1f);
        notice.addView(noticeBody);

        TextView footnote = text(
                "FPS aktual bergantung pada dukungan aplikasi target, layar, suhu, dan batas perangkat.",
                12, MUTED, false);
        LinearLayout.LayoutParams footnoteParams = topMargin(18);
        page.addView(footnote, footnoteParams);

        return scroll;
    }

    private void updateProfile() {
        Profile profile = PROFILES[selectedIndex];
        configValue.setText(profile.value);
        selectedProfile.setText("Profil " + profile.fps + " FPS");
        copyButton.setText("Salin key dan nilai");

        for (int i = 0; i < PROFILES.length; i++) {
            TextView choice = (TextView) profileChoices.getChildAt(i);
            boolean selected = i == selectedIndex;
            choice.setText(PROFILES[i].fps + " FPS");
            choice.setTextColor(selected ? Color.WHITE : INK);
            choice.setBackground(rounded(selected ? ACCENT : CANVAS, 12));
        }
    }

    private void copyConfiguration() {
        Profile profile = PROFILES[selectedIndex];
        String value = "gamecube_frame_interpolation_key=" + profile.value;
        ClipboardManager clipboard = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
        clipboard.setPrimaryClip(ClipData.newPlainText("FPS profile", value));
        Toast.makeText(this, "Konfigurasi disalin", Toast.LENGTH_SHORT).show();
    }

    private TextView text(String value, int sizeSp, int color, boolean bold) {
        TextView view = new TextView(this);
        view.setText(value);
        view.setTextSize(sizeSp);
        view.setTextColor(color);
        if (bold) {
            view.setTypeface(Typeface.DEFAULT, Typeface.BOLD);
        }
        return view;
    }

    private GradientDrawable rounded(int color, int radiusDp) {
        GradientDrawable shape = new GradientDrawable();
        shape.setColor(color);
        shape.setCornerRadius(dp(radiusDp));
        return shape;
    }

    private LinearLayout.LayoutParams bottomMargin(int marginDp) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        params.bottomMargin = dp(marginDp);
        return params;
    }

    private LinearLayout.LayoutParams topMargin(int marginDp) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(marginDp);
        return params;
    }

    private int dp(int value) {
        return Math.round(value * getResources().getDisplayMetrics().density);
    }

    private static final class Profile {
        final int fps;
        final String value;

        Profile(int fps, String value) {
            this.fps = fps;
            this.value = value;
        }
    }
}
