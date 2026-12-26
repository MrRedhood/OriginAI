#!/usr/bin/env python3
"""Actual regression for stale logcat records across sequential ABI runs."""
import tempfile,pathlib,subprocess
with tempfile.TemporaryDirectory() as d:
 p=pathlib.Path(d)/'raw.log'
 p.write_text('12-26 A I OriginAI: PASS abi=arm64-v8a hash=old\n12-26 B I OriginAI: INUNDATION_V12_OK abi=arm64-v8a hash=old\n12-26 C I OriginAI: V3_OK abi=armeabi-v7a hash=new\n')
 cmd=['bash','tools/filter-native-probe-log.sh','armeabi-v7a',str(p)]
 out=subprocess.check_output(cmd,text=True)
 assert 'PASS' not in out and 'arm64-v8a' not in out and 'V3_OK abi=armeabi-v7a' in out
 p.write_text(p.read_text()+'12-26 D I OriginAI: PASS abi=armeabi-v7a hash=new\n')
 out=subprocess.check_output(cmd,text=True);assert out.count('PASS abi=armeabi-v7a ')==1
 p.write_text(p.read_text()+'12-26 E I OriginAI: FAIL checkpoint app-private storage unavailable\n')
 out=subprocess.check_output(cmd,text=True);assert 'FAIL checkpoint' in out
 assert subprocess.run(['bash','tools/filter-native-probe-log.sh','invalid',str(p)],capture_output=True).returncode==2
print('Native probe stale-ABI log regression passed')
