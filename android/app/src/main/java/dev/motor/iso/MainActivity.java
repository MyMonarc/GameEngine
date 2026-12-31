package dev.motor.iso;

import com.google.androidgamesdk.GameActivity;

public class MainActivity extends GameActivity {
    static { System.loadLibrary("engine"); }
}
