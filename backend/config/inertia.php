<?php

return [
    'pages' => [
        'ensure_pages_exist' => false,

        // Match the existing Vue directory on case-sensitive filesystems.
        'paths' => [resource_path('js/Pages')],

        'extensions' => ['js', 'jsx', 'svelte', 'ts', 'tsx', 'vue'],
    ],
];
