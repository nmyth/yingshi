package com.fongmi.android.tv.ui.dialog;

import android.annotation.SuppressLint;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.fragment.app.Fragment;
import androidx.fragment.app.FragmentActivity;
import androidx.recyclerview.widget.GridLayoutManager;
import androidx.viewbinding.ViewBinding;

import com.fongmi.android.tv.R;
import com.fongmi.android.tv.bean.Episode;
import com.fongmi.android.tv.databinding.DialogEpisodeGridBinding;
import com.fongmi.android.tv.ui.adapter.EpisodeAdapter;
import com.fongmi.android.tv.ui.base.ViewType;
import com.fongmi.android.tv.utils.ResUtil;
import com.google.android.material.textview.MaterialTextView;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/** The episode grid: one continuous page, range shortcuts above it and a reverse toggle. */
public class EpisodeGridDialog extends BaseBottomSheetDialog implements EpisodeAdapter.OnClickListener {

    private static final int RANGE_STEP = 20;

    private final List<Episode> shown = new ArrayList<>();
    private DialogEpisodeGridBinding binding;
    private List<Episode> episodes;
    private EpisodeAdapter adapter;
    private boolean reverse;
    private int spanCount;

    public static EpisodeGridDialog create() {
        return new EpisodeGridDialog();
    }

    public EpisodeGridDialog reverse(boolean reverse) {
        this.reverse = reverse;
        return this;
    }

    public EpisodeGridDialog episodes(List<Episode> episodes) {
        this.episodes = episodes;
        return this;
    }

    public void show(FragmentActivity activity) {
        for (Fragment f : activity.getSupportFragmentManager().getFragments()) if (f instanceof EpisodeGridDialog) return;
        show(activity.getSupportFragmentManager(), null);
    }

    @Override
    protected ViewBinding getBinding(@NonNull LayoutInflater inflater, @Nullable ViewGroup container) {
        return binding = DialogEpisodeGridBinding.inflate(inflater, container, false);
    }

    @Override
    protected void initView() {
        spanCount = ResUtil.isLand(requireActivity()) ? 10 : 5;
        binding.recycler.setHasFixedSize(true);
        binding.recycler.setItemAnimator(null);
        binding.recycler.setLayoutManager(new GridLayoutManager(requireContext(), spanCount));
        binding.recycler.setAdapter(adapter = new EpisodeAdapter(this, ViewType.GRID, new ArrayList<>()));
        binding.reverse.setOnClickListener(view -> {
            reverse = !reverse;
            rebuild();
        });
        rebuild();
    }

    @SuppressLint("NotifyDataSetChanged")
    private void rebuild() {
        shown.clear();
        if (episodes != null) shown.addAll(episodes);
        if (reverse) Collections.reverse(shown);
        adapter.addAll(shown);
        binding.reverse.setText(reverse ? "倒序 ⇄" : "正序 ⇄");
        buildRanges();
        binding.recycler.post(() -> {
            int position = adapter.getPosition();
            if (position > 0) binding.recycler.scrollToPosition(position);
        });
    }

    private void buildRanges() {
        binding.ranges.removeAllViews();
        LayoutInflater inflater = LayoutInflater.from(requireContext());
        for (int start = 0; start < shown.size(); start += RANGE_STEP) {
            int from = start + 1;
            int to = Math.min(start + RANGE_STEP, shown.size());
            MaterialTextView chip = (MaterialTextView) inflater.inflate(R.layout.adapter_episode_range, binding.ranges, false);
            chip.setText(from + "-" + to);
            int target = start;
            chip.setOnClickListener(view -> binding.recycler.scrollToPosition(target));
            binding.ranges.addView(chip);
        }
    }

    @Override
    public void onItemClick(Episode item) {
        ((EpisodeAdapter.OnClickListener) requireActivity()).onItemClick(item);
        dismiss();
    }
}
