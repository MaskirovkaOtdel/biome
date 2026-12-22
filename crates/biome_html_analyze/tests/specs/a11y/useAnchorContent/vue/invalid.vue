<!-- should generate diagnostics -->
<template>
  <a></a>
  <a>    </a>
  <a aria-hidden="true">content</a>
  <a aria-hidden>content</a>
  <a><span aria-hidden="true">content</span></a>
  <a><div aria-hidden="true"><span>nested content</span></div></a>

  <!-- Image without alt attribute -->
  <a><img /></a>

  <!-- Image with empty alt attribute -->
  <a><img alt="" /></a>

  <!-- Void elements that never provide accessible content -->
  <a><br /></a>
  <a><hr /></a>

  <!-- Hidden input is not accessible -->
  <a><input type="hidden" /></a>

  <!-- title and aria-labelledby alone do not provide anchor content -->
  <a title="Go to settings page"></a>
  <a aria-labelledby="dashboard-label"></a>
  <a :title="label">    </a>

  <!-- An aria-label bound to an empty string provides no accessible name -->
  <a :aria-label="''"></a>
  <a :aria-label="'   '"></a>

  <!-- A hidden component cannot provide accessible content -->
  <a><CustomIcon aria-hidden="true"></CustomIcon></a>
</template>
