package org.originai.benchmark;

import android.app.Activity;
import android.app.ActivityManager;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.os.Build;
import android.os.Bundle;
import android.os.Debug;
import android.util.AtomicFile;
import android.util.Log;
import android.view.WindowManager;
import android.widget.*;
import org.json.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.*;

public final class MainActivity extends Activity {
    static final int[] POPULATIONS={5,100,1000,10000,100000};
    static final long SEED=12345;
    static final String TAG="OriginAIBench";
    static native String runNative(int population,int days,int budget,long seed,int recordLimit,int format,Object callback);
    private static final ExecutorService executor=Executors.newSingleThreadExecutor();
    private volatile boolean destroyed;
    private RunControl active;
    private Spinner population,saveFormat;
    private CheckBox reserve;
    private EditText days,budget;
    private TextView status,report;
    private Button run,cancel,copy,share;
    private String lastReport="";
    private AtomicFile reportFile;
    private String nativeError;

    public final class RunControl {
        volatile boolean cancelled;
        final boolean automated;
        final String runId;
        RunControl(boolean automated){
            this.automated=automated;
            String id=getIntent().getStringExtra("originai_benchmark_run_id");
            this.runId=id!=null&&id.matches("[0-9a-f]{32}")?id:"manual";
        }
        public boolean shouldCancel(){return cancelled;}
        public void onProgress(int completed,int pending,int inProgress,long calls,long work){
            runOnUiThread(()->{
                if(!destroyed&&active==this)
                    status.setText("Completed day "+completed+" • remaining "+pending+
                        " • partial day "+inProgress+"\n"+calls+" bounded calls • "+work+" work units");
            });
        }
    }
    private int dp(int n){return Math.round(n*getResources().getDisplayMetrics().density);}
    private TextView text(LinearLayout root,String value,int sp){
        TextView t=new TextView(this);t.setText(value);t.setTextSize(sp);t.setPadding(0,dp(8),0,dp(4));root.addView(t);return t;
    }
    private EditText number(LinearLayout root,String label,String value){
        text(root,label,15); EditText t=new EditText(this);t.setSingleLine(true);
        t.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);t.setText(value);root.addView(t);return t;
    }
    private Button button(LinearLayout root,String title,Runnable action){
        Button b=new Button(this);b.setText(title);b.setOnClickListener(v->action.run());root.addView(b);return b;
    }
    @Override public void onCreate(Bundle saved){
        super.onCreate(saved);
        try{System.loadLibrary("originai");System.loadLibrary("originai_benchmark");}
        catch(UnsatisfiedLinkError e){nativeError=e.toString();}
        reportFile=new AtomicFile(new File(getFilesDir(),"last-benchmark.json"));
        ScrollView scroll=new ScrollView(this);LinearLayout root=new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);root.setPadding(dp(16),dp(12),dp(16),dp(24));
        scroll.addView(root);setContentView(scroll);
        text(root,"OriginAI • ABI 10 native benchmark",25);
        text(root,"Offline engine benchmark only. No rendering or FPS measurement. One worker; deterministic seed 12345. RSS is the app process lifetime high-water mark; restart the app process for a clean comparison.",14);
        text(root,"Shared-world scenario",16);
        population=new Spinner(this);String[] labels={"5 — canonical founders","100 — synthetic","1,000 — synthetic","10,000 — synthetic","100,000 — stretch (may exhaust RAM)"};
        ArrayAdapter<String> adapter=new ArrayAdapter<>(this,android.R.layout.simple_spinner_item,labels);
        adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        population.setAdapter(adapter);population.setSelection(2);root.addView(population);
        reserve=new CheckBox(this);
        reserve.setText("Synthetic evidence reserve: up to 110,000 lifetime records (living and initial cap unchanged at 100,000)");
        reserve.setEnabled(false);root.addView(reserve);
        population.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener(){
            public void onItemSelected(android.widget.AdapterView<?> parent,android.view.View v,int pos,long id){
                if(pos!=4)reserve.setChecked(false);
                reserve.setEnabled(active==null&&pos==4);
            }
            public void onNothingSelected(android.widget.AdapterView<?> parent){reserve.setChecked(false);reserve.setEnabled(false);}
        });
        text(root,"Persistence format",16);
        saveFormat=new Spinner(this);
        ArrayAdapter<String> formatAdapter=new ArrayAdapter<>(this,android.R.layout.simple_spinner_item,
            new String[]{"Compact dictionary (recommended) — OAI11D","Legacy compact — OAI10Z"});
        formatAdapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        saveFormat.setAdapter(formatAdapter);saveFormat.setSelection(0);root.addView(saveFormat);
        days=number(root,"Simulation days (1–365)","10");budget=number(root,"Work units per call (256–65,536)","4096");
        run=button(root,"Run benchmark",()->{
            try{
                int p=POPULATIONS[population.getSelectedItemPosition()],d=Integer.parseInt(days.getText().toString()),b=Integer.parseInt(budget.getText().toString());
                if(d<1||d>365||b<256||b>65536)throw new NumberFormatException();
                int recordLimit=p==100000&&reserve.isChecked()?110000:0;
                int format=saveFormat.getSelectedItemPosition()==0?11:10;
                if(p==100000)new AlertDialog.Builder(this).setTitle("Stretch scenario").setMessage("May take a long time or exhaust available memory. The OS may terminate this app. Start with 1,000 or 10,000 on low-memory devices. The optional reserve raises the lifetime record limit only; it does not guarantee a longer successful simulation or save.").setNegativeButton("Cancel",null).setPositiveButton("Continue",(dialog,w)->start(p,d,b,recordLimit,format,false)).show();
                else start(p,d,b,recordLimit,format,false);
            }catch(NumberFormatException e){status.setText("Enter days 1–365 and work units 256–65,536.");}
        });
        cancel=button(root,"Cancel after current bounded operation",()->{if(active!=null){active.cancelled=true;status.setText("Cancellation requested…");}});
        status=text(root,nativeError==null?"Ready":"Could not load native libraries: "+nativeError,15);
        text(root,"Last report (JSON)",18);
        report=text(root,"No saved report",12);report.setTextIsSelectable(true);
        copy=button(root,"Copy report",()->{
            ClipboardManager c=(ClipboardManager)getSystemService(CLIPBOARD_SERVICE);
            c.setPrimaryClip(ClipData.newPlainText("OriginAI benchmark JSON",lastReport));
            Toast.makeText(this,"Copied benchmark JSON",Toast.LENGTH_SHORT).show();
        });
        share=button(root,"Share report",()->{
            Intent send=new Intent(Intent.ACTION_SEND);send.setType("text/plain");send.putExtra(Intent.EXTRA_TEXT,lastReport);
            try{startActivity(Intent.createChooser(send,"Share benchmark JSON"));}catch(android.content.ActivityNotFoundException e){status.setText("No sharing app available; use Copy.");}
        });
        loadPrevious();controls(false);
        if(getIntent().getBooleanExtra("originai_benchmark_autorun",false))start(1000,2,4096,0,11,true);
    }
    private void loadPrevious(){
        try(FileInputStream in=reportFile.openRead()){
            ByteArrayOutputStream out=new ByteArrayOutputStream();byte[] buf=new byte[4096];int n;
            while((n=in.read(buf))!=-1){if(out.size()+n>65536)return;out.write(buf,0,n);}
            lastReport=new JSONObject(new String(out.toByteArray(),StandardCharsets.UTF_8)).toString(2);
            report.setText(lastReport);
        }catch(IOException|JSONException ignored){/* missing/corrupt old report never invalidates new run */}
    }
    private void controls(boolean running){
        run.setEnabled(!running&&nativeError==null);cancel.setEnabled(running);
        population.setEnabled(!running);days.setEnabled(!running);budget.setEnabled(!running);reserve.setEnabled(!running&&population.getSelectedItemPosition()==4);saveFormat.setEnabled(!running);
        copy.setEnabled(!running&&!lastReport.isEmpty());share.setEnabled(!running&&!lastReport.isEmpty());
        if(running)getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        else getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
    }
    private JSONObject deviceInfo() throws JSONException {
        ActivityManager m=(ActivityManager)getSystemService(ACTIVITY_SERVICE);
        ActivityManager.MemoryInfo info=new ActivityManager.MemoryInfo();m.getMemoryInfo(info);
        JSONObject d=new JSONObject();d.put("manufacturer",Build.MANUFACTURER);d.put("model",Build.MODEL);
        d.put("android_release",Build.VERSION.RELEASE);d.put("api",Build.VERSION.SDK_INT);
        JSONArray abis=new JSONArray();for(String abi:Build.SUPPORTED_ABIS)abis.put(abi);
        d.put("supported_abis",abis);d.put("total_ram_bytes",info.totalMem);d.put("available_ram_bytes",info.availMem);
        d.put("low_memory",info.lowMemory);d.put("app_memory_class_mib",m.getMemoryClass());
        d.put("native_heap_allocated_bytes_after",Debug.getNativeHeapAllocatedSize());return d;
    }
    private void start(int p,int d,int b,int recordLimit,int format,boolean automated){
        if(active!=null||destroyed)return;
        RunControl control=new RunControl(automated);active=control;controls(true);
        status.setText("Initializing shared world…");
        executor.execute(()->{
            JSONObject result;
            try{
                if(nativeError!=null)throw new IllegalStateException(nativeError);
                result=new JSONObject(runNative(p,d,b,SEED,recordLimit,format,control));
            }catch(Exception|LinkageError e){
                result=new JSONObject();
                try{result.put("schema","originai.android.benchmark.v1");result.put("status","error");result.put("stage","java_or_jni");result.put("error",e.toString());}catch(JSONException impossible){}
            }
            try{result.put("device",deviceInfo());}catch(Exception ignored){}
            String writeError="";
            FileOutputStream out=null;
            try{out=reportFile.startWrite();out.write(result.toString().getBytes(StandardCharsets.UTF_8));reportFile.finishWrite(out);out=null;}
            catch(IOException e){if(out!=null)reportFile.failWrite(out);writeError=" (report could not be saved)";}
            if(automated){
                try{result.put("run_id",control.runId);}catch(JSONException impossible){}
                Log.i(TAG,"ORIGINAI_BENCHMARK_REPORT "+result.toString());
                JSONObject pop=result.optJSONObject("population");
                JSONObject execution=result.optJSONObject("execution");
                boolean ok="passed".equals(result.optString("status"))&&pop!=null&&pop.optInt("completed_day")==2&&execution!=null&&execution.optInt("workers")==1&&result.optInt("population_initial")==1000&&result.optInt("abi_version")==10&&result.optInt("requested_record_limit",-1)==0&&result.optInt("persistence_format_version")==11&&"OAI11D".equals(result.optString("persistence_format"))&&result.optBoolean("save_load_hash_equal");
                Log.i(TAG,(ok?"ORIGINAI_BENCHMARK_OK":"ORIGINAI_BENCHMARK_FAIL")+" run_id="+control.runId+" abi="+result.optString("abi")+" hash="+result.optString("state_hash"));
            }
            final JSONObject finished=result;final String suffix=writeError;
            runOnUiThread(()->{
                if(destroyed||active!=control)return;
                active=null;try{lastReport=finished.toString(2);}catch(JSONException e){lastReport=finished.toString();}
                report.setText(lastReport);status.setText("Status: "+finished.optString("status")+" • "+finished.optString("stage")+suffix);controls(false);
            });
        });
    }
    @Override protected void onStop(){super.onStop();if(active!=null)active.cancelled=true;}
    @Override protected void onDestroy(){destroyed=true;if(active!=null)active.cancelled=true;super.onDestroy();}
}
