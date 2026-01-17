use tauri::Manager;
use std::thread;
use std::time::Duration;

const INJECT_SCRIPT: &str = r#"
(function() {
    if (window.__xjtu_grade_injected) return;
    window.__xjtu_grade_injected = true;

    var isExpanded = false;
    var scanResult = null;

    function init() {
        createUI();
        setInterval(function() {
            var cells = document.querySelectorAll('.jqx-grid-cell');
            if (cells.length > 0) {
                scanGrades();
            }
        }, 3000);
        setTimeout(scanGrades, 1500);
    }

    function createUI() {
        var fab = document.createElement('div');
        fab.id = 'xjtu-fab';
        fab.style.cssText = "position:fixed;bottom:20px;right:20px;width:56px;height:56px;background:linear-gradient(135deg,#ff6b6b,#ee5a5a);border-radius:50%;box-shadow:0 4px 15px rgba(255,107,107,0.4);z-index:2147483647;display:flex;align-items:center;justify-content:center;cursor:pointer;transition:transform 0.2s;";
        fab.innerHTML = '<span style="color:#fff;font-size:20px;">?</span>';
        fab.onclick = togglePanel;
        document.body.appendChild(fab);

        var panel = document.createElement('div');
        panel.id = 'xjtu-panel';
        panel.style.cssText = "position:fixed;bottom:0;left:0;right:0;max-height:50vh;background:#fff;border-radius:16px 16px 0 0;box-shadow:0 -4px 20px rgba(0,0,0,0.15);z-index:2147483646;font-family:system-ui,sans-serif;display:none;flex-direction:column;transform:translateY(100%);transition:transform 0.3s ease;";

        var header = document.createElement('div');
        header.style.cssText = "padding:12px 16px;background:linear-gradient(90deg,#ff6b6b,#ee5a5a);border-radius:16px 16px 0 0;display:flex;justify-content:space-between;align-items:center;";
        header.innerHTML = '<span style="font-weight:600;font-size:15px;color:#fff;">未评教成绩</span><div><button id="xjtu-refresh" style="padding:6px 14px;margin-right:8px;border:none;background:#fff;color:#ff6b6b;border-radius:20px;font-size:13px;">刷新</button><button id="xjtu-close" style="padding:6px 14px;border:none;background:rgba(255,255,255,0.25);color:#fff;border-radius:20px;font-size:13px;">收起</button></div>';
        panel.appendChild(header);

        var content = document.createElement('div');
        content.id = 'xjtu-content';
        content.style.cssText = "overflow-y:auto;padding:12px 16px;flex:1;background:#fafafa;";
        content.innerHTML = "<div style='text-align:center;color:#999;padding:30px;'>点击查看</div>";
        panel.appendChild(content);

        document.body.appendChild(panel);

        document.getElementById('xjtu-close').onclick = togglePanel;
        document.getElementById('xjtu-refresh').onclick = function() {
            document.getElementById('xjtu-content').innerHTML = "<div style='text-align:center;color:#999;padding:30px;'>扫描中...</div>";
            setTimeout(scanGrades, 200);
        };
    }

    function togglePanel() {
        var panel = document.getElementById('xjtu-panel');
        var fab = document.getElementById('xjtu-fab');
        isExpanded = !isExpanded;
        if (isExpanded) {
            panel.style.display = 'flex';
            setTimeout(function() { panel.style.transform = 'translateY(0)'; }, 10);
            fab.style.transform = 'scale(0)';
            setTimeout(function() { fab.style.display = 'none'; }, 200);
            if (scanResult) updateUI(scanResult);
        } else {
            panel.style.transform = 'translateY(100%)';
            fab.style.display = 'flex';
            setTimeout(function() { fab.style.transform = 'scale(1)'; }, 10);
            setTimeout(function() { panel.style.display = 'none'; }, 300);
        }
    }

    function scanGrades() {
        var results = [];
        var rows = document.querySelectorAll('tr');

        rows.forEach(function(row) {
            var rowText = row.innerText || '';
            if (rowText.indexOf('未评教') === -1) return;

            var cells = row.querySelectorAll('td');
            if (cells.length < 10) return;

            var courseName = '';
            if (cells[2]) {
                var span = cells[2].querySelector('span');
                courseName = span ? (span.getAttribute('title') || span.innerText || '').trim() : cells[2].innerText.trim();
            }

            if (!courseName || courseName.length < 2) return;

            var scores = [];
            var scoreIdx = 1;

            cells.forEach(function(td) {
                var style = td.getAttribute('style') || '';
                if (style.indexOf('display') !== -1 && style.indexOf('none') !== -1) {
                    var span = td.querySelector('span');
                    if (span) {
                        var val = (span.getAttribute('title') || span.innerText || '').trim();
                        if (val && /^\d+$/.test(val)) {
                            var num = parseInt(val);
                            if (num >= 1 && num <= 100 && val.length <= 3) {
                                scores.push({ name: '组成' + scoreIdx, value: num });
                                scoreIdx++;
                            }
                        }
                    }
                }
            });

            if (courseName && scores.length > 0) {
                results.push({ name: courseName, scores: scores });
            }
        });

        scanResult = { count: results.length, courses: results };
        updateFab(results.length);
        if (isExpanded) updateUI(scanResult);
    }

    function updateFab(count) {
        var fab = document.getElementById('xjtu-fab');
        if (fab) {
            if (count > 0) {
                fab.innerHTML = '<span style="color:#fff;font-size:18px;font-weight:bold;">' + count + '</span>';
            } else {
                fab.innerHTML = '<span style="color:#fff;font-size:20px;">0</span>';
            }
        }
    }

    function updateUI(data) {
        var contentEl = document.getElementById('xjtu-content');
        if (!contentEl) return;

        if (data.count === 0) {
            contentEl.innerHTML = "<div style='text-align:center;color:#999;padding:30px;'>未发现隐藏成绩<br><small style='font-size:12px;'>请进入成绩查询页面</small></div>";
            return;
        }

        var html = "<div style='color:#666;font-size:12px;margin-bottom:12px;padding:8px 12px;background:#fff3f3;border-radius:8px;'>发现 <b style=\"color:#ff6b6b;\">" + data.count + "</b> 门未评教课程</div>";

        data.courses.forEach(function(item) {
            html += "<div style='background:#fff;border-radius:10px;padding:14px;margin-bottom:10px;box-shadow:0 2px 8px rgba(0,0,0,0.06);'>";
            html += "<div style='font-weight:600;color:#333;margin-bottom:10px;font-size:15px;border-bottom:1px solid #eee;padding-bottom:8px;'>" + item.name + "</div>";
            item.scores.forEach(function(s) {
                var color = s.value >= 90 ? '#52c41a' : (s.value >= 60 ? '#1890ff' : '#ff4d4f');
                html += "<div style='display:flex;justify-content:space-between;padding:6px 0;'><span style='color:#888;font-size:14px;'>" + s.name + "</span><span style='font-weight:600;font-size:15px;color:" + color + ";'>" + s.value + "</span></div>";
            });
            html += "</div>";
        });

        contentEl.innerHTML = html;
    }

    setTimeout(init, 1500);
})();
"#;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let window = app.get_webview_window("main");

            if let Some(win) = window {
                let win_clone = win.clone();
                thread::spawn(move || {
                    loop {
                        thread::sleep(Duration::from_secs(3));
                        let _ = win_clone.eval(INJECT_SCRIPT);
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}